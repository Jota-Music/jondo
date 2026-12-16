use std::sync::Arc;

use crate::catalog::domain::id::hex_to_base62;
use crate::catalog::views::adapters::spotify::{api::*, session::*};
use crate::shared::kernel::app::format::hex;

pub(super) async fn context_uris(
    client: &reqwest::Client,
    session: &Arc<Session>,
    uri: &str,
) -> Result<Vec<String>, String> {
    context_pages(client, session, uri, usize::MAX).await
}

/// Reads a context page by page. A radio context never reports the end, so the
/// caller bounds how many pages it follows.
pub(crate) async fn context_pages(
    client: &reqwest::Client,
    session: &Arc<Session>,
    uri: &str,
    pages: usize,
) -> Result<Vec<String>, String> {
    let mut uris = Vec::new();
    let mut path = format!("/context-resolve/v1/{uri}");
    let mut read = 0usize;
    loop {
        let response = authorized(session, "spotify context", || {
            client.get(format!("{SPCLIENT}{path}"))
        })
        .await?;
        let status = response.status();
        if !status.is_success() {
            return Err(format!("spotify context answered {status}"));
        }

        let value = response
            .json()
            .await
            .map_err(|error| format!("spotify context: {error}"))?;

        track_uris(&value, &mut uris);
        read += 1;
        if read >= pages {
            break;
        }

        let Some(next) = next_page(&value) else {
            break;
        };

        path = format!("/{}", next.trim_start_matches("hm://"));
    }

    Ok(uris)
}

pub(crate) fn track_uris(value: &serde_json::Value, uris: &mut Vec<String>) {
    let pages = value.get("pages").and_then(serde_json::Value::as_array);
    let values: Vec<&serde_json::Value> = pages
        .map(|pages| pages.iter().collect())
        .unwrap_or_else(|| vec![value]);

    for page in values {
        let Some(tracks) = page.get("tracks").and_then(serde_json::Value::as_array) else {
            continue;
        };

        for track in tracks {
            if let Some(uri) = track
                .get("uri")
                .and_then(serde_json::Value::as_str)
                .filter(|uri| uri.starts_with("spotify:track:"))
            {
                uris.push(uri.to_owned());
            } else if let Some(uri) = track
                .get("gid")
                .and_then(serde_json::Value::as_str)
                .and_then(track_gid)
            {
                uris.push(uri);
            }
        }
    }
}

/// A context page may carry the track as its raw 16-byte gid instead of a uri.
fn track_gid(gid: &str) -> Option<String> {
    use base64::Engine as _;
    let bytes = base64::engine::general_purpose::STANDARD.decode(gid).ok()?;
    (bytes.len() == 16).then(|| format!("spotify:track:{}", hex_to_base62(&hex(&bytes))))
}

pub(crate) fn next_page(value: &serde_json::Value) -> Option<&str> {
    value
        .get("pages")
        .and_then(serde_json::Value::as_array)
        .and_then(|pages| {
            pages.iter().rev().find_map(|page| {
                page.get("next_page_url")
                    .and_then(serde_json::Value::as_str)
            })
        })
        .or_else(|| {
            value
                .get("next_page_url")
                .and_then(serde_json::Value::as_str)
        })
}
