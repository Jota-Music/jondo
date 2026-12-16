use std::sync::Arc;

use crate::catalog::views::adapters::spotify::{api::*, session::*};

pub(super) async fn profile_json(
    client: &reqwest::Client,
    session: &Arc<Session>,
    path: &str,
) -> Result<serde_json::Value, String> {
    let response = authorized(session, "spotify profile", || {
        client.get(format!("{SPCLIENT}{path}"))
    })
    .await?;
    let status = response.status();
    if !status.is_success() {
        return Err(format!("spotify profile answered {status}"));
    }

    response
        .json()
        .await
        .map_err(|error| format!("spotify profile: {error}"))
}

pub(super) fn escape(value: &str) -> String {
    url::form_urlencoded::byte_serialize(value.as_bytes()).collect()
}

pub(super) fn cover_url(value: &str) -> Option<String> {
    if value.is_empty() {
        return None;
    }

    if value.starts_with("https://") || value.starts_with("http://") {
        return Some(value.to_owned());
    }

    let rest = value
        .strip_prefix("spotify:image:")
        .or_else(|| value.strip_prefix("spotify:mosaic:"))?;
    let id = rest.split(':').next().filter(|id| !id.is_empty())?;
    Some(format!("{IMAGE_HOST}{id}"))
}
