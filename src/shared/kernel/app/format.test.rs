use super::*;

#[test]
fn time_is_mm_ss() {
    assert_eq!(time(0.0), "00:00");
    assert_eq!(time(59.9), "00:59");
    assert_eq!(time(60.0), "01:00");
    assert_eq!(time(3599.0), "59:59");
}

#[test]
fn hex_is_lowercase_and_compact() {
    assert_eq!(hex(&[0x0a, 0xff]), "0aff");
    assert_eq!(hex(&[]), "");
}
