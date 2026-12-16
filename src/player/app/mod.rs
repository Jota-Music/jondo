use super::domain::{Queue, Repeat};
use crate::catalog::domain::Song;
pub(crate) fn external_playlist(id: &str) -> bool {
    id.starts_with("spotify:collection:")
        || id.starts_with("spotify:playlist:")
        || id.starts_with("youtube:playlist:")
}

pub(crate) fn repeat_name(repeat: Repeat) -> &'static str {
    match repeat {
        Repeat::Off => "off",
        Repeat::All => "all",
        Repeat::One => "one",
    }
}

pub(crate) fn parse_repeat(value: &str) -> Option<Repeat> {
    match value {
        "off" => Some(Repeat::Off),
        "all" => Some(Repeat::All),
        "one" => Some(Repeat::One),
        _ => None,
    }
}

pub(crate) fn playable(songs: &[Song]) -> Vec<Song> {
    songs.iter().filter(|song| !song.broken).cloned().collect()
}

pub(crate) enum Playback {
    Toggle,
    Start(Vec<Song>),
}

pub(crate) fn toggle_list(queue: &Queue, songs: &[Song]) -> Playback {
    if queue.same(songs) {
        Playback::Toggle
    } else {
        Playback::Start(songs.to_vec())
    }
}

/// Rebuilding a shuffled queue would permute it again on a second click.
pub(crate) fn restart_current(queue: &Queue, songs: &[Song], index: usize) -> bool {
    queue.same(songs)
        && songs
            .get(index)
            .is_some_and(|song| queue.current().is_some_and(|current| current.id == song.id))
}

#[cfg(test)]
mod tests {
    use super::*;
    fn song(id: &str) -> Song {
        Song {
            id: id.into(),
            ..Default::default()
        }
    }

    #[test]
    fn toggling_matches_membership_but_restarting_matches_the_clicked_song() {
        let mut queue = Queue::default();
        queue.set(vec![song("a"), song("b")], 0);
        let list = [song("b"), song("a")];
        assert!(matches!(toggle_list(&queue, &list), Playback::Toggle));
        assert!(restart_current(&queue, &list, 1));
        assert!(!restart_current(&queue, &list, 0));
        assert!(!restart_current(&queue, &list, 2));
        assert!(matches!(toggle_list(&queue,&[]),Playback::Start(list) if list.is_empty()));
    }

    #[test]
    fn broken_tracks_are_skipped_in_visible_order() {
        let songs = playable(&[
            song("b"),
            Song {
                broken: true,
                ..song("x")
            },
            song("a"),
        ]);
        assert_eq!(
            songs.iter().map(|s| s.id.as_str()).collect::<Vec<_>>(),
            ["b", "a"]
        );
    }
}
