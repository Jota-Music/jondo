use super::{apply_mode, tagged};
use crate::catalog::domain::Song;
use crate::player::domain::Repeat;
use crate::player::views::adapters::Player;
use crate::rooms::domain::wire;

// The relay dispatches on `t` and the web client ignores a frame without it,
// so a control that reaches the wire bare is a queue edit nobody applies.
#[test]
fn a_frame_always_carries_its_kind() {
    let control = tagged(serde_json::json!({ "action": "enqueue" }), "control");
    assert_eq!(control["t"], "control");
    assert_eq!(control["action"], "enqueue");

    let state = tagged(serde_json::json!({ "playing": true }), "state");
    assert_eq!(state["t"], "state");
}

// The order a shuffled queue carries is the order every member plays, so the
// mode on the wire only moves the flag: permuting here would give this member
// a sequence nobody else hears.
#[test]
fn a_mode_frame_moves_the_flag_without_reordering() {
    let mut player = Player::new(0.7, false);
    let songs: Vec<Song> = ["a", "b", "c"]
        .into_iter()
        .map(|id| Song {
            id: id.to_owned(),
            ..Default::default()
        })
        .collect();
    player.queue.set(songs, 0);

    apply_mode(
        &mut player,
        &wire::Playback {
            shuffle: Some(true),
            repeat: Some("one".to_owned()),
            ..Default::default()
        },
    );

    assert!(player.queue.shuffle, "the frame turns shuffle on");
    assert_eq!(player.repeat, Repeat::One, "and carries the repeat mode");
    let order: Vec<&str> = player
        .queue
        .songs
        .iter()
        .map(|song| song.id.as_str())
        .collect();
    assert_eq!(order, ["a", "b", "c"], "the wire already carries the order");

    apply_mode(&mut player, &wire::Playback::default());
    assert!(
        player.queue.shuffle,
        "a frame without a mode keeps the flag"
    );
    assert_eq!(player.repeat, Repeat::One, "and keeps the repeat mode");
}
