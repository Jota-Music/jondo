use std::collections::HashSet;

use crate::shared::browser;

/// The browsers on this machine whose jar holds a YouTube session.
pub fn available() -> Vec<&'static str> {
    let mut names: Vec<&'static str> = Vec::new();
    for jar in browser::jars() {
        if names.contains(&jar.name) {
            continue;
        }

        if browser::header(&jar).is_ok_and(|header| full(&header)) {
            names.push(jar.name);
        }
    }

    names
}

/// The `Cookie` header for youtube.com from the first profile of that browser
/// that holds a session. A partial jar (one that only signs requests) is kept
/// as a fallback, since it is still more than nothing.
pub fn cookies(name: &str) -> Result<String, String> {
    let mut partial = None;
    let mut last = None;
    let mut found = false;
    for jar in browser::jars()
        .into_iter()
        .filter(|jar| jar.name.eq_ignore_ascii_case(name))
    {
        found = true;
        match browser::header(&jar) {
            Ok(header) if header.is_empty() => {}
            Ok(header) => {
                if full(&header) {
                    return Ok(header);
                }

                if partial.is_none() {
                    partial = Some(header);
                }
            }
            Err(error) => last = Some(error),
        }
    }

    if let Some(header) = partial {
        return Ok(header);
    }

    if !found {
        return Err(format!("{name} has no cookie jar"));
    }

    Err(last.unwrap_or_else(|| format!("{name} is not signed in to YouTube")))
}

/// Whether the cookies can open the account's own lists, which is what the
/// settings panel calls a full session. `SAPISID` alone signs requests but
/// leaves private playlists closed.
pub fn full(cookies: &str) -> bool {
    cookies.split(';').any(|pair| {
        pair.trim()
            .split_once('=')
            .is_some_and(|(name, _)| matches!(name, "__Secure-3PSID" | "__Secure-1PSID" | "SSID"))
    })
}

/// Whether two headers name the same Google session, ignoring the cookies
/// YouTube rotates. A browser read can then refresh a stored snapshot without
/// changing accounts.
pub fn same(a: &str, b: &str) -> bool {
    sapisid(a).is_some() && sapisid(a) == sapisid(b)
}

/// Turns whatever the user pasted into a `Cookie` header: a cookies.txt export
/// (tab separated), a `Cookie:` header, or the pairs themselves. Nothing comes
/// back when there is no `SAPISID`, since that is what signs the request.
pub fn parse_cookies(text: &str) -> Option<String> {
    let mut pairs: Vec<(String, String)> = Vec::new();
    for line in text.lines() {
        // A Netscape jar marks the HttpOnly cookies with `#HttpOnly_` in front
        // of the domain, and the session cookies (SAPISID, __Secure-3PSID,
        // SSID) are exactly the HttpOnly ones.
        let line = line.trim();
        let line = line.strip_prefix("#HttpOnly_").unwrap_or(line).trim();
        if line.is_empty() || line.starts_with('#') {
            continue;
        }

        if line.contains('\t') {
            let fields: Vec<&str> = line.split('\t').collect();
            if fields.len() >= 7 {
                pairs.push((fields[5].trim().to_owned(), fields[6].trim().to_owned()));
            }

            continue;
        }

        let line = line.strip_prefix("Cookie:").unwrap_or(line).trim();
        for part in line.split(';') {
            if let Some((name, value)) = part.split_once('=') {
                pairs.push((name.trim().to_owned(), value.trim().to_owned()));
            }
        }
    }

    let mut out = String::new();
    let mut seen = HashSet::new();
    for (name, value) in pairs {
        if name.is_empty() || value.is_empty() || !seen.insert(name.clone()) {
            continue;
        }

        if !out.is_empty() {
            out.push_str("; ");
        }

        out.push_str(&name);
        out.push('=');
        out.push_str(&value);
    }

    (sapisid(&out).is_some()).then_some(out)
}

pub(super) fn sapisid(cookies: &str) -> Option<&str> {
    cookies
        .split(';')
        .filter_map(|pair| pair.trim().split_once('='))
        .find(|(name, _)| matches!(*name, "SAPISID" | "__Secure-3PAPISID"))
        .map(|(_, value)| value)
}

/// Marks a request as the account the jar holds: the cookie itself and the
/// SAPISID headers YouTube checks it against. No hash means no account, and
/// the request stays anonymous.
pub(super) fn sign(
    request: reqwest::RequestBuilder,
    cookies: &str,
    origin: &str,
) -> reqwest::RequestBuilder {
    let Some(hash) = sapisid_hash(cookies, origin) else {
        return request;
    };

    request
        .header(reqwest::header::COOKIE, cookies)
        .header("X-Goog-AuthUser", "0")
        .header("X-Origin", origin)
        .header(reqwest::header::AUTHORIZATION, hash)
}

pub(super) fn sapisid_hash(cookies: &str, origin: &str) -> Option<String> {
    use sha1::{Digest, Sha1};
    let secret = sapisid(cookies)?;
    let stamp = std::time::SystemTime::now()
        .duration_since(std::time::UNIX_EPOCH)
        .map(|value| value.as_secs())
        .unwrap_or_default();
    let mut hasher = Sha1::new();
    hasher.update(format!("{stamp} {secret} {origin}"));
    let digest = hasher.finalize();
    let hash = crate::shared::kernel::app::format::hex(&digest);
    Some(format!("SAPISIDHASH {stamp}_{hash}"))
}
