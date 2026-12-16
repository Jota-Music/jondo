use super::*;

#[test]
fn other_crates_only_report_problems() {
    assert!(wanted(log::Level::Info, "jondo::shell::runtime"));
    assert!(wanted(log::Level::Debug, "jondo"));
    assert!(!wanted(log::Level::Debug, "gpui"));
    assert!(!wanted(log::Level::Info, "smithay_client_toolkit"));
    assert!(wanted(log::Level::Warn, "smithay_client_toolkit"));
    assert!(wanted(log::Level::Error, "wgpu_core"));
}

#[test]
fn a_missing_system_ui_font_is_not_reported() {
    let missing =
        "failed to load font Font { family: \".SystemUIFont\", weight: FontWeight(400.0) }";
    assert!(missed_system_font(&format!("{missing}: no font found")));
    assert!(!missed_system_font(
        "failed to load font Font { family: \"Inter Variable\" }: no font found"
    ));
}

#[test]
fn a_panic_is_kept_next_to_the_state() {
    let dir = std::env::temp_dir().join(format!("jondo-crash-{}", std::process::id()));
    let _ = std::fs::remove_dir_all(&dir);
    crate::shared::storage::use_home(&dir);
    // Another test may have pinned the home first, and the first call wins: the
    // crash goes to whatever the store actually kept, so it is read from there.
    let dir = crate::shared::storage::dir().expect("a home to write to");
    let _ = std::fs::remove_file(dir.join("crash.log"));

    crash("thread 'main' at src/main.rs:1:1: boom");
    crash("thread 'jondo-store' at src/x.rs:2:2: second");

    let text = std::fs::read_to_string(dir.join("crash.log")).expect("the crash log");
    assert!(text.contains("boom"), "{text}");
    assert_eq!(text.lines().count(), 2, "{text}");
}

#[test]
fn the_buffer_keeps_the_last_lines() {
    for index in 0..LIMIT + 5 {
        push(format!("line {index}"));
    }

    let text = text();
    assert!(text.contains(&format!("line {}", LIMIT + 4)));
    assert!(!text.contains("line 0\n"));
}
