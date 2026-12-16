use super::Youtube;
use crate::catalog::app::ranking::{merge, queries, scored};
use crate::catalog::domain::{Song, Video};

/// Every video that can stand for the song, best match first. Both the
/// artist-first query, the one a person would type, and the album query are
/// searched and merged: an album whose name matches another track buries the
/// song it belongs to, and the artist query still surfaces its official upload.
/// Each result list keeps YouTube's own order as a small penalty, so the first
/// row a person would see wins unless a later match is clearly better.
pub async fn candidates(youtube: &Youtube, song: &Song) -> Result<Vec<Video>, String> {
    let mut found = Vec::new();
    let mut failure = None;

    for query in queries(song) {
        match youtube.search(&query).await {
            Ok(videos) => found.extend(scored(videos, song)),
            Err(error) => {
                failure.get_or_insert(error);
            }
        }
    }

    if found.is_empty() {
        return match failure {
            Some(error) => Err(error),
            None => Ok(Vec::new()),
        };
    }

    Ok(merge(found))
}
