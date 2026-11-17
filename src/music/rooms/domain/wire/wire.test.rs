use super::{ServerMessage, WireSong};
use crate::shared::music::domain::{Song, Source};

#[test]
fn wire_songs_convert_both_ways() {
    let json = r#"{
        "id":"youtube:abc",
        "url":"",
        "name":"Track",
        "duration":120,
        "share":{"id":"abc","url":""},
        "album":{"id":"","title":"Album","url":"","covers":["https://cover"]},
        "artists":[{"id":"","name":"Artist","source":""}],
        "youtubeId":"abc"
    }"#;
    let wire: WireSong = serde_json::from_str(json).expect("wire song");
    let song = Song::from(wire.clone());
    assert_eq!(song.name, "Track");
    assert_eq!(song.artists, ["Artist"]);
    assert_eq!(song.album, "Album");
    assert_eq!(song.cover.as_deref(), Some("https://cover"));
    assert_eq!(song.video(), Some("abc"));
    assert_eq!(song.video_id.as_deref(), Some("youtube:track:abc"));
    assert_eq!(song.source, Source::YouTube);

    let back = serde_json::to_value(WireSong::from(&song)).expect("jondo song");
    assert_eq!(back["youtubeId"], "abc");
    assert_eq!(back["album"]["title"], "Album");
    assert_eq!(back["artists"][0]["name"], "Artist");
    assert!(back.get("video_id").is_none());
}

#[test]
fn wire_songs_keep_the_artist_and_album_ids() {
    // The app keeps 32 hex gids; the wire carries the public base62 form the
    // other client asks its API with.
    const ARTIST: &str = "6YZOLlgZ38qVDSxVv9xg0G";
    const ALBUM: &str = "6DgEXDfT48iZWwhn2kcRM0";
    let json = format!(
        r#"{{
        "id":"spotify:track:xyz",
        "name":"Track",
        "album":{{"id":"spotify:album:{ALBUM}","title":"Album"}},
        "artists":[{{"id":"spotify:artist:{ARTIST}","name":"Artist"}}],
        "youtubeId":null,
        "playlistId":"youtube:playlist:PLabc"
    }}"#
    );
    let wire: WireSong = serde_json::from_str(&json).expect("wire song");
    let song = Song::from(wire.clone());
    assert_eq!(
        song.album_id.as_deref().map(str::len),
        Some("spotify:album:".len() + 32)
    );
    assert_eq!(song.artist_ids[0].len(), "spotify:artist:".len() + 32);

    let back = serde_json::to_value(WireSong::from(&song)).expect("jondo song");
    assert_eq!(back["artists"][0]["id"], format!("spotify:artist:{ARTIST}"));
    assert_eq!(back["album"]["id"], format!("spotify:album:{ALBUM}"));
    assert_eq!(song.playlist_id.as_deref(), Some("youtube:playlist:PLabc"));
    assert_eq!(back["playlistId"], "youtube:playlist:PLabc");
}

#[test]
fn wire_songs_keep_one_channel_id_form() {
    // The channel id is the same in both clients; a bare one is completed with
    // the prefix, never stripped.
    let json = r#"{
        "id":"youtube:abc",
        "name":"Track",
        "album":{"id":"","title":"YouTube"},
        "artists":[{"id":"UCY4YovmJwl4_BivQ-LkzU2A","name":"Artist","source":"youtube"}]
    }"#;
    let wire: WireSong = serde_json::from_str(json).expect("wire song");
    let song = Song::from(wire);
    assert_eq!(
        song.artist_ids,
        ["youtube:channel:UCY4YovmJwl4_BivQ-LkzU2A"]
    );

    let back = serde_json::to_value(WireSong::from(&song)).expect("jondo song");
    assert_eq!(
        back["artists"][0]["id"],
        "youtube:channel:UCY4YovmJwl4_BivQ-LkzU2A"
    );
    assert_eq!(back["artists"][0]["source"], "youtube");
}

#[test]
fn control_messages_keep_camel_case() {
    let msg: ServerMessage =
        serde_json::from_str(r#"{"t":"control","action":"seek","positionMs":1500}"#)
            .expect("control");
    let ServerMessage::Control(control) = msg else {
        panic!("not a control");
    };

    assert_eq!(control.action, "seek");
    assert_eq!(control.position_ms, 1500.0);
}

/// The share names the track the way both clients write it: the whole id, not
/// the last segment.
/// A liked-songs collection is a provider URI, and the frame carries it that
/// way even though the app names it by kind.
#[test]
fn a_playlist_id_keeps_the_provider_spelling() {
    let song = Song {
        id: "spotify:track:abc".to_owned(),
        playlist_id: Some("spotify:collection:tifieme".to_owned()),
        source: Source::Spotify,
        ..Default::default()
    };
    let wire = serde_json::to_value(WireSong::from(&song)).expect("jondo song");
    assert_eq!(wire["playlistId"], "spotify:user:tifieme:collection");
}

#[test]
fn a_share_carries_the_whole_track_id() {
    let song = Song {
        id: "spotify:track:abc".to_owned(),
        source: Source::Spotify,
        ..Default::default()
    };
    let wire = serde_json::to_value(WireSong::from(&song)).expect("jondo song");
    assert_eq!(wire["share"]["id"], "spotify:track:abc");
    assert_eq!(wire["share"]["url"], "https://open.spotify.com/track/abc");

    let video = Song {
        id: "youtube:track:xyz".to_owned(),
        source: Source::YouTube,
        video_id: Some("youtube:track:xyz".to_owned()),
        ..Default::default()
    };
    let wire = serde_json::to_value(WireSong::from(&video)).expect("jondo song");
    assert_eq!(wire["share"]["id"], "youtube:track:xyz");
    assert_eq!(wire["share"]["url"], "https://www.youtube.com/watch?v=xyz");
}

/// Jota writes the track and album links next to their ids, and the incoming
/// song keeps the track one so a round trip does not drop it.
#[test]
fn a_song_carries_the_track_and_album_links() {
    let song = Song {
        id: "spotify:track:abc".to_owned(),
        name: "Track".to_owned(),
        album: "Album".to_owned(),
        album_id: Some("spotify:album:3503aea60c664c9ab043cd06a1f841be".to_owned()),
        uri: Some("spotify:track:abc".to_owned()),
        source: Source::Spotify,
        ..Default::default()
    };

    let wire = serde_json::to_value(WireSong::from(&song)).expect("jondo song");
    assert_eq!(wire["url"], "spotify:track:abc");
    assert_eq!(wire["album"]["url"], wire["album"]["id"]);

    let back = Song::from(serde_json::from_value::<WireSong>(wire).expect("wire song"));
    assert_eq!(back.uri.as_deref(), Some("spotify:track:abc"));

    let video = Song {
        id: "youtube:track:xyz".to_owned(),
        source: Source::YouTube,
        video_id: Some("youtube:track:xyz".to_owned()),
        ..Default::default()
    };
    let wire = serde_json::to_value(WireSong::from(&video)).expect("jondo song");
    assert_eq!(wire["url"], "https://www.youtube.com/watch?v=xyz");
    assert_eq!(wire["album"]["url"], "");
}

/// The empty optionals are left off the frame, the way Jota's `omitempty`
/// writes them.
#[test]
fn empty_fields_are_left_off() {
    let song = Song {
        id: "spotify:track:abc".to_owned(),
        name: "Track".to_owned(),
        artists: vec!["Artist".to_owned()],
        album: "Album".to_owned(),
        source: Source::Spotify,
        ..Default::default()
    };

    let wire = serde_json::to_value(WireSong::from(&song)).expect("jondo song");
    assert!(wire.get("youtubeId").is_none());
    assert!(wire.get("playlistId").is_none());
    assert!(wire.get("broken").is_none());
    assert!(wire["album"].get("year").is_none());
    assert!(wire["artists"][0].get("id").is_none());
    assert!(wire["artists"][0].get("source").is_none());
}
