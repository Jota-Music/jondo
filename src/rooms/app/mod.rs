pub(crate) mod saved;
use std::time::Duration;

/// Every frame names its kind in `t`: the relay dispatches on it and the web
/// client drops a frame without one, so a control that lost its tag never
/// reaches the other members.
pub(crate) fn tagged(mut value: serde_json::Value, kind: &str) -> serde_json::Value {
    if let Some(object) = value.as_object_mut() {
        object.insert("t".to_owned(), serde_json::Value::String(kind.to_owned()));
    }

    value
}

pub(crate) fn accept_sample(
    pending_start: bool,
    loading: bool,
    seeking: bool,
    since_control: Duration,
) -> bool {
    !pending_start && !loading && !seeking && since_control >= Duration::from_secs(3)
}

/// The shortest round trip in the rolling window gives the clock estimate.
pub(crate) fn sample_offset(samples: &mut Vec<(u64, i64)>, round_trip: u64, offset: i64) -> i64 {
    samples.push((round_trip, offset));
    if samples.len() > 12 {
        samples.remove(0);
    }
    samples
        .iter()
        .min_by_key(|(trip, _)| *trip)
        .map_or(offset, |(_, offset)| *offset)
}

#[test]
fn the_fastest_clock_sample_expires() {
    let mut samples = vec![(1, 90)];
    for _ in 0..11 {
        assert_eq!(sample_offset(&mut samples, 4, 50), 90);
    }
    assert_eq!(sample_offset(&mut samples, 5, 20), 50);
}

#[test]
fn controls_take_priority_for_three_seconds() {
    assert!(!accept_sample(
        false,
        false,
        false,
        Duration::from_millis(2999)
    ));
    assert!(accept_sample(false, false, false, Duration::from_secs(3)));
    assert!(!accept_sample(false, false, true, Duration::from_secs(4)));
}
