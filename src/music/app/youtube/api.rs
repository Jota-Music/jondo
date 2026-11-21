pub(super) const PLAYER_URL: &str = "https://www.youtube.com/youtubei/v1/player";
/// The same host the player API talks to, so a search reuses the connection it
/// already opened, and it never answered slower than `music.youtube.com`.
pub(super) const WEB_SEARCH_URL: &str = "https://www.youtube.com/youtubei/v1/search";
pub(super) const BROWSE_URL: &str = "https://www.youtube.com/youtubei/v1/browse";
pub(super) const RESOLVE_URL: &str = "https://www.youtube.com/youtubei/v1/navigation/resolve_url";
pub(super) const CHANNEL_FILTER: &str = "EgIQAg==";
pub(super) const CHANNEL_PLAYLISTS: &str = "EglwbGF5bGlzdHPyBgoKCEIGCgIQaCIA";
pub(super) const PLAYLIST_FILTER: &str = "EgIQAw==";
pub(super) const CHANNEL_VIDEOS: &str = "EgZ2aWRlb3PyBgQKAjoA";
pub(super) const DEFAULT_KEY: &str = "AIzaSyAO_FJ2SlqU8Q4STEHLGCilw_Y9_11qcW8";
pub(super) const HOMEPAGE: &str = "https://www.youtube.com/";
pub(super) const LIBRARY_PAGE: &str = "https://www.youtube.com/feed/playlists";
pub(super) const BROWSER_AGENT: &str = "Mozilla/5.0 (X11; Linux x86_64) AppleWebKit/537.36 (KHTML, like Gecko) Chrome/131.0.0.0 Safari/537.36";
