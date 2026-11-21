use crate::music::app::Player;
use crate::music::app::parse_repeat;
use crate::music::domain::wire;

mod dial;
mod queue;
mod round;
mod sample;

/// Every frame names its kind in `t`: the relay dispatches on it and the web
/// client drops a frame without one, so a control that lost its tag never
/// reaches the other members.
fn tagged(mut value: serde_json::Value, kind: &str) -> serde_json::Value {
    if let Some(object) = value.as_object_mut() {
        object.insert("t".to_owned(), serde_json::Value::String(kind.to_owned()));
    }

    value
}

/// Applies the mode a playback frame carries. Shuffle only moves the flag: a
/// shuffled queue travels already permuted, so permuting again would give this
/// member an order nobody else plays.
fn apply_mode(player: &mut Player, playback: &wire::Playback) {
    if let Some(on) = playback.shuffle {
        player.queue.flag_shuffle(on);
    }

    if let Some(repeat) = playback.repeat.as_deref().and_then(parse_repeat) {
        player.repeat = repeat;
    }
}

#[cfg(test)]
#[path = "sync.test.rs"]
mod tests;

fn hex(color: gpui::Rgba) -> String {
    let channel = |value: f32| (value.clamp(0.0, 1.0) * 255.0).round() as u8;
    format!(
        "#{:02x}{:02x}{:02x}",
        channel(color.r),
        channel(color.g),
        channel(color.b)
    )
}
