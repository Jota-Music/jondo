use super::*;
use crate::catalog::domain::Song;

fn song(id: &str) -> Song {
    Song {
        id: id.to_owned(),
        ..Default::default()
    }
}

#[test]
fn next_honours_repeat_and_order() {
    let mut queue = Queue::default();
    queue.set(vec![song("a"), song("b"), song("c")], 0);

    assert_eq!(queue.next_index(Repeat::Off), Some(1));
    queue.at = 2;
    assert_eq!(queue.next_index(Repeat::Off), None);
    assert_eq!(queue.next_index(Repeat::All), Some(0));
    assert_eq!(queue.next_index(Repeat::One), Some(2));
}

#[test]
fn previous_honours_repeat_and_order() {
    let mut queue = Queue::default();
    queue.set(vec![song("a"), song("b"), song("c")], 0);

    assert_eq!(queue.previous_index(Repeat::Off), None);
    assert_eq!(queue.previous_index(Repeat::All), Some(2));
    assert_eq!(queue.previous_index(Repeat::One), Some(0));
    queue.at = 1;
    assert_eq!(queue.previous_index(Repeat::Off), Some(0));
}

#[test]
fn ahead_lists_what_the_queue_plays_next() {
    let mut queue = Queue::default();
    queue.set(vec![song("a"), song("b"), song("c"), song("d")], 0);
    let ids = |songs: Vec<&Song>| {
        songs
            .into_iter()
            .map(|song| song.id.clone())
            .collect::<Vec<_>>()
    };

    assert_eq!(ids(queue.ahead(Repeat::Off, 2)), ["b", "c"]);
    assert_eq!(ids(queue.ahead(Repeat::Off, 9)), ["b", "c", "d"]);
    assert!(queue.ahead(Repeat::One, 2).is_empty());

    queue.at = 3;
    assert!(queue.ahead(Repeat::Off, 2).is_empty());
    assert_eq!(ids(queue.ahead(Repeat::All, 2)), ["a", "b"]);
    assert_eq!(ids(queue.ahead(Repeat::All, 9)), ["a", "b", "c"]);
}

#[test]
fn ahead_lists_what_the_queue_plays_next_after_shuffle() {
    let mut queue = Queue::default();
    queue.set((0..6).map(|i| song(&format!("s{i}"))).collect(), 2);
    queue.set_shuffle(true, Some(7));

    let at = queue.at;
    let expected = (1..=3)
        .map(|step| queue.songs[(at + step) % 6].id.clone())
        .collect::<Vec<_>>();
    let ahead = queue
        .ahead(Repeat::All, 3)
        .into_iter()
        .map(|song| song.id.clone())
        .collect::<Vec<_>>();

    assert_eq!(ahead, expected);
}

#[test]
fn moving_keeps_the_current_track_selected() {
    let mut queue = Queue::default();
    queue.set(vec![song("a"), song("b"), song("c"), song("d")], 2);

    queue.move_song(0, 3);
    let ids: Vec<&str> = queue.songs.iter().map(|song| song.id.as_str()).collect();
    assert_eq!(ids, ["b", "c", "d", "a"]);
    assert_eq!(queue.at, 1);
    assert_eq!(queue.current().map(|song| song.id.as_str()), Some("c"));

    queue.move_song(1, 0);
    assert_eq!(queue.at, 0);
    assert_eq!(queue.current().map(|song| song.id.as_str()), Some("c"));
}

#[test]
fn removing_keeps_the_current_track_valid() {
    let mut queue = Queue::default();
    queue.set(vec![song("a"), song("b"), song("c")], 2);
    queue.remove(0);
    assert_eq!(queue.current().map(|song| song.id.as_str()), Some("c"));
    assert_eq!(queue.at, 1);
}

#[test]
fn queue_edits_travel_incrementally() {
    let prev = vec![song("a"), song("b")];
    let added = vec![song("a"), song("x"), song("b")];
    match delta(&prev, &added) {
        Some(Edit::Enqueue { songs, at }) => {
            assert_eq!(at, 1);
            assert_eq!(songs[0].id, "x");
        }
        _ => panic!("an insert is an enqueue"),
    }

    let mut linked = prev.clone();
    linked[1].video_id = Some("video".to_owned());
    match delta(&prev, &linked) {
        Some(Edit::Video { id, video }) => {
            assert_eq!(id, "b");
            assert_eq!(video, "video");
        }
        _ => panic!("a resolved video is a youtube edit"),
    }

    // The app holds the composed id, the wire the bare one: same video.
    let bare = vec![
        song("a"),
        Song {
            video_id: Some("video".to_owned()),
            ..song("b")
        },
    ];
    let composed = vec![
        song("a"),
        Song {
            video_id: Some("youtube:track:video".to_owned()),
            ..song("b")
        },
    ];
    assert!(delta(&bare, &composed).is_none());
    assert!(delta(&composed, &bare).is_none());
    match delta(&prev, &composed) {
        Some(Edit::Video { video, .. }) => assert_eq!(video, "video"),
        _ => panic!("the wire carries the bare video id"),
    }

    assert!(delta(&prev, &[song("b"), song("a")]).is_none());
    assert!(delta(&prev, &[song("a")]).is_none());
}

#[test]
fn seeded_shuffle_matches_on_every_member() {
    let songs = (0..12)
        .map(|index| song(&format!("song-{index}")))
        .collect::<Vec<_>>();
    let mut first = Queue::default();
    let mut second = Queue::default();
    first.set(songs.clone(), 4);
    second.set(songs, 4);

    first.set_shuffle(true, Some(42));
    second.set_shuffle(true, Some(42));
    let ids = |queue: &Queue| {
        queue
            .songs
            .iter()
            .map(|song| song.id.clone())
            .collect::<Vec<_>>()
    };

    assert_eq!(ids(&first), ids(&second));
    assert_eq!(first.current().map(|song| song.id.as_str()), Some("song-4"));
}

// The web client's own sequence for these seeds. A room is one play order, so
// the same seed has to draw the same permutation on both members.
#[test]
fn seeded_shuffle_draws_the_same_order_as_the_web_client() {
    let songs = (0..12)
        .map(|index| song(&format!("song-{index}")))
        .collect::<Vec<_>>();
    fn ids(queue: &Queue) -> Vec<&str> {
        queue.songs.iter().map(|song| song.id.as_str()).collect()
    }
    let mut first = Queue::default();
    first.set(songs.clone(), 0);
    first.set_shuffle(true, Some(42));
    assert_eq!(
        ids(&first),
        [
            "song-2", "song-0", "song-5", "song-10", "song-9", "song-11", "song-3", "song-1",
            "song-6", "song-8", "song-4", "song-7"
        ]
    );

    let mut second = Queue::default();
    second.set(songs, 0);
    second.set_shuffle(true, Some(7));
    assert_eq!(
        ids(&second),
        [
            "song-7", "song-10", "song-3", "song-5", "song-1", "song-8", "song-2", "song-4",
            "song-6", "song-9", "song-11", "song-0"
        ]
    );
}

/// A video id arrives bare and is stored the way the rest of the app writes it.
#[test]
fn a_linked_video_keeps_the_composed_form() {
    let mut queue = Queue::default();
    queue.set(vec![song("a")], 0);
    queue.update_video("a", "abc");
    assert_eq!(
        queue.songs[0].video_id.as_deref(),
        Some("youtube:track:abc")
    );
    queue.update_video("a", "youtube:track:abc");
    assert_eq!(
        queue.songs[0].video_id.as_deref(),
        Some("youtube:track:abc")
    );
}

/// A revision can move without the wire seeing anything: re-applying a video the
/// room already has must not send the whole queue.
#[test]
fn a_queue_the_wire_already_has_is_not_resent() {
    let bare = vec![
        song("a"),
        Song {
            video_id: Some("video".to_owned()),
            ..song("b")
        },
    ];
    let composed = vec![
        song("a"),
        Song {
            video_id: Some("youtube:track:video".to_owned()),
            ..song("b")
        },
    ];
    assert!(shared(&bare, &composed));
    assert!(shared(&composed, &bare));
    assert!(shared(&[], &[]));
    assert!(!shared(&bare, &[song("b"), song("a")]));
    assert!(!shared(&bare, &[song("a")]));
}

#[test]
fn every_queue_change_moves_the_revision() {
    let mut queue = Queue::default();
    let start = queue.revision;
    queue.set(vec![song("a"), song("b"), song("c")], 0);
    let set = queue.revision;
    assert_ne!(set, start, "a new queue is a new revision");

    queue.insert(vec![song("x")], 1);
    let inserted = queue.revision;
    assert_ne!(inserted, set, "an insert is a new revision");

    queue.move_song(0, 2);
    let moved = queue.revision;
    assert_ne!(moved, inserted, "a move is a new revision");

    queue.remove(0);
    assert_ne!(queue.revision, moved, "a removal is a new revision");
}

#[test]
fn inserting_keeps_the_announced_position() {
    let mut queue = Queue::default();
    queue.set(vec![song("a"), song("b"), song("c")], 0);
    queue.insert(vec![song("x")], 1);
    let ids = queue
        .songs
        .iter()
        .map(|song| song.id.as_str())
        .collect::<Vec<_>>();
    assert_eq!(ids, ["a", "x", "b", "c"]);
}

#[test]
fn inserting_keeps_duplicates_and_handles_an_empty_queue() {
    let mut queue = Queue::default();
    queue.insert(vec![song("a")], 0);
    assert_eq!(queue.current().map(|song| song.id.as_str()), Some("a"));
    assert_eq!(queue.at, 0);

    queue.insert(vec![song("b")], 1);
    queue.set(vec![song("a"), song("b")], 0);
    queue.insert(vec![song("a")], 2);
    let ids = queue
        .songs
        .iter()
        .map(|song| song.id.as_str())
        .collect::<Vec<_>>();
    assert_eq!(ids, ["a", "b", "a"]);
    assert_eq!(queue.current().map(|song| song.id.as_str()), Some("a"));
    assert!(queue.same(&[song("a"), song("a"), song("b")]));
    assert!(!queue.same(&[song("a"), song("b")]));
}

#[test]
fn replacing_now_keeps_the_queue() {
    let mut queue = Queue::default();
    queue.set(vec![song("a"), song("b"), song("c")], 1);
    let before = queue.revision;
    assert!(queue.replace_current(song("x")));
    let ids = queue
        .songs
        .iter()
        .map(|song| song.id.as_str())
        .collect::<Vec<_>>();
    assert_eq!(ids, ["a", "x", "c"]);
    assert_eq!(queue.at, 1);
    assert_ne!(queue.revision, before);
    assert!(!Queue::default().replace_current(song("x")));
}
