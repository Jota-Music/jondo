use super::*;
use std::collections::BTreeMap;

#[test]
fn toggle_normalizes_adds_and_removes_with_a_grave() {
    let mut follows = vec![];
    let mut follows_at = BTreeMap::new();
    let mut follows_graves = BTreeMap::new();
    let follow = Follow {
        id: "UC1".to_owned(),
        kind: FollowKind::Channel,
        ..Default::default()
    };

    assert!(toggle(
        &mut follows,
        &mut follows_at,
        &mut follows_graves,
        &follow
    ));
    assert_eq!(follows.len(), 1);
    assert_eq!(follows[0].id, "youtube:channel:UC1");
    assert_eq!(follows[0].name, "UC1");
    assert_eq!(follows[0].source, Some(Source::YouTube));
    assert!(follows_at.contains_key("youtube:channel:UC1"));

    let added = follows[0].clone();
    assert!(toggle(
        &mut follows,
        &mut follows_at,
        &mut follows_graves,
        &added
    ));
    assert!(follows.is_empty());
    assert!(!follows_at.contains_key("youtube:channel:UC1"));
    assert!(follows_graves.contains_key("youtube:channel:UC1"));
}

#[test]
fn toggle_ignores_empty_targets() {
    let mut follows = vec![];
    let mut follows_at = BTreeMap::new();
    let mut follows_graves = BTreeMap::new();

    assert!(!toggle(
        &mut follows,
        &mut follows_at,
        &mut follows_graves,
        &Follow::default()
    ));
    assert!(follows.is_empty() && follows_at.is_empty() && follows_graves.is_empty());
}

#[test]
fn merge_dedupes_and_reads_catalog_metadata() {
    let stored = Follow {
        id: "spotify:artist:abc".to_owned(),
        name: "abc".to_owned(),
        kind: FollowKind::Artist,
        ..Default::default()
    };
    let library_follow = Follow {
        id: "spotify:artist:abc".to_owned(),
        name: "Stored name".to_owned(),
        kind: FollowKind::Artist,
        ..Default::default()
    };
    let artist = ArtistView {
        id: "abc".to_owned(),
        name: "Resolved".to_owned(),
        image: Some("cover".to_owned()),
        ..Default::default()
    };
    let user = UserView {
        username: "bob".to_owned(),
        name: "Bob".to_owned(),
        ..Default::default()
    };

    let entries = merge(
        std::slice::from_ref(&stored),
        std::slice::from_ref(&library_follow),
        &["bob".to_owned()],
        |id| (id == "spotify:artist:abc").then_some(&artist),
        |_| None,
        |id| (id == "spotify:user:bob").then_some(&user),
    );

    assert_eq!(entries.len(), 2);
    assert_eq!(entries[0].name, "Resolved");
    assert_eq!(entries[0].image.as_deref(), Some("cover"));
    assert_eq!(entries[1].id, "spotify:user:bob");
    assert_eq!(entries[1].name, "Bob");
}
