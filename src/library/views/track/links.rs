use crate::catalog::domain::Song;

pub(super) fn page_link(page: &str, id: &str) -> Option<String> {
    if page == "channel" {
        let id = crate::catalog::domain::id::bare(&crate::catalog::domain::id::channel(id))
            .trim()
            .to_owned();
        if id.is_empty() {
            return None;
        }

        return Some(if id.starts_with('@') {
            format!("https://www.youtube.com/{id}")
        } else {
            format!("https://www.youtube.com/channel/{id}")
        });
    }

    if page == "playlist"
        && let Some(list) = id.strip_prefix("youtube:playlist:")
    {
        return Some(format!("https://www.youtube.com/playlist?list={list}"));
    }

    let spotify = crate::catalog::domain::id::bare(id);
    if spotify.len() < 21
        || spotify.len() > 22
        || !spotify.chars().all(|c| c.is_ascii_alphanumeric())
    {
        return None;
    }

    Some(format!("https://open.spotify.com/{page}/{spotify}"))
}

pub(super) fn radio_id(id: &str) -> String {
    let track = id.strip_prefix("spotify:track:").unwrap_or(id);
    crate::catalog::domain::id::playlist(&format!("spotify:radio:{track}"))
}

pub(super) fn spotify_link(song: &Song) -> Option<String> {
    if song.source != crate::catalog::domain::Source::Spotify {
        return None;
    }

    let id = song.id.strip_prefix("spotify:track:").unwrap_or(&song.id);
    if id.len() < 21 || id.len() > 22 {
        return None;
    }

    Some(format!("https://open.spotify.com/track/{id}"))
}

pub(super) fn youtube_link(song: &Song) -> Option<String> {
    if song.source == crate::catalog::domain::Source::Local {
        return None;
    }

    song.video()
        .map(|id| format!("https://www.youtube.com/watch?v={id}"))
}
