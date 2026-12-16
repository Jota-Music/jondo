use std::sync::Mutex;
use std::time::{Duration, Instant};

use super::api::*;
use super::cache::Cache;
use super::cookies::full;
use crate::shared::kernel::app::mutex;

mod library;
mod playlist;
mod search;

/// A logged-out YouTube answers the library page with a shell and a `200`, so
/// the round trip alone cannot tell a dead session from an empty account.
pub const EXPIRED: &str = "YouTube closed the session";

/// Whether an answer says the session no longer signs requests, which is what
/// starts the re-import and what stops a cached copy from masking it.
pub fn expired(error: &str) -> bool {
    error.contains("401 Unauthorized") || error == EXPIRED
}

/// How long a visitor token stays credible. YouTube ties it to a session that
/// ages out, and a stale one is what a bot check answers.
const VISITOR_TTL: Duration = Duration::from_secs(5 * 60);

/// A homepage that just failed is usually a bot check: asking again on the next
/// resolve keeps it failing, so the retry waits.
pub(super) const VISITOR_BACKOFF: Duration = Duration::from_secs(30);

#[derive(Clone, Copy)]
pub(super) struct Client {
    pub(super) name: &'static str,
    pub(super) version: &'static str,
    pub(super) number: u32,
    pub(super) agent: &'static str,
    pub(super) device_make: &'static str,
    pub(super) device_model: &'static str,
    pub(super) os_name: &'static str,
    pub(super) os_version: &'static str,
}

/// The client that carries a browser session. The others exist to resolve
/// streams and searches anonymously; only `WEB` answers with the account's own
/// library when the cookies are in the request.
pub(super) const WEB: Client = Client {
    name: "WEB",
    version: "2.20241126.01.00",
    number: 1,
    agent: BROWSER_AGENT,
    device_make: "",
    device_model: "",
    os_name: "",
    os_version: "",
};

pub(super) const CLIENTS: [Client; 3] = [
    Client {
        name: "VISIONOS",
        version: "1.02",
        number: 101,
        agent: "Mozilla/5.0 (Macintosh; Intel Mac OS X 15_7_3) AppleWebKit/605.1.15 (KHTML, like Gecko) Version/26.0 Safari/605.1.15",
        device_make: "Apple",
        device_model: "RealityDevice17,1",
        os_name: "visionOS",
        os_version: "26.5.23O471",
    },
    Client {
        name: "ANDROID_VR",
        version: "1.62.27",
        number: 28,
        agent: "com.google.android.apps.youtube.vr.oculus/1.62.27 (Linux; U; Android 12; GB) gzip",
        device_make: "Oculus",
        device_model: "Quest 3",
        os_name: "Android",
        os_version: "12",
    },
    Client {
        name: "IOS",
        version: "20.10.4",
        number: 5,
        agent: "com.google.ios.youtube/20.10.4 (iPhone16,2; U; CPU iOS 18_3_2 like Mac OS X)",
        device_make: "Apple",
        device_model: "iPhone16,2",
        os_name: "iOS",
        os_version: "18.3.2.22D82",
    },
];

pub use crate::catalog::domain::{Stream, Video};

#[derive(Default)]
pub(super) struct Visitor {
    pub(super) id: String,
    pub(super) key: String,
    /// When the homepage was last read, whatever it carried: a page without a
    /// token must not be fetched again on every resolve.
    pub(super) at: Option<Instant>,
    /// A homepage that just failed is not asked again until this passes.
    pub(super) blocked: Option<Instant>,
}

impl Visitor {
    /// A token kept from a previous run: it is adopted as freshly read, so the
    /// in-memory window starts now instead of at the write.
    pub(super) fn resumed(id: &str, key: &str) -> Self {
        Self {
            id: id.to_owned(),
            key: key.to_owned(),
            at: Some(Instant::now()),
            blocked: None,
        }
    }

    pub(super) fn ready(&self, now: Instant) -> bool {
        self.at.is_some_and(|at| at.elapsed() < VISITOR_TTL)
            || self.blocked.is_some_and(|until| now < until)
    }
}

#[derive(Default)]
pub(super) struct Session {
    pub(super) cookies: String,
}

pub struct Youtube {
    pub(super) http: reqwest::Client,
    pub(super) visitor: Mutex<Option<Visitor>>,
    /// Held for the length of a homepage refresh, never on the request path:
    /// the queue resolves in parallel and one slow fetch must not stall it.
    pub(super) refreshing: tokio::sync::Mutex<()>,
    pub(super) session: Mutex<Option<Session>>,
    pub(super) cache: Cache,
}

impl Default for Youtube {
    fn default() -> Self {
        Self::new()
    }
}

impl Youtube {
    /// Everything lives in memory: a test or a one-shot caller gets no side
    /// effects, and no state from a previous run.
    pub fn new() -> Self {
        Self::with_cache(false)
    }

    /// The app keeps what YouTube handed out between runs: a signed URL is
    /// good for hours, and a visitor token saves the homepage scrape at launch.
    /// It lives in its own folder so a backup scan of the config folder never
    /// mistakes it for one.
    pub fn persisted() -> Self {
        Self::with_cache(true)
    }

    fn with_cache(persist: bool) -> Self {
        Self {
            http: reqwest::Client::builder()
                .http1_only()
                .timeout(Duration::from_secs(20))
                .build()
                .unwrap_or_default(),
            visitor: Mutex::new(None),
            refreshing: tokio::sync::Mutex::new(()),
            session: Mutex::new(None),
            cache: Cache::load(persist),
        }
    }

    pub fn set_session(&self, cookies: &str) {
        let cookies = cookies.trim();
        let mut session = mutex::lock(&self.session);
        if session
            .as_ref()
            .is_some_and(|current| current.cookies == cookies)
        {
            return;
        }

        // A different session means a different account or a refreshed set of
        // cookies: the list on disk belongs to the session that fetched it, so
        // it goes. Adopting the stored session at boot is not a change.
        let switched = session.is_some();
        *session = (!cookies.is_empty()).then(|| Session {
            cookies: cookies.to_owned(),
        });
        drop(session);
        if switched {
            let _ = crate::settings::views::storage::cache::forget("youtube/library");
        }
    }

    pub fn signed_in(&self) -> bool {
        mutex::lock(&self.session).is_some()
    }

    pub fn full(&self) -> bool {
        mutex::lock(&self.session)
            .as_ref()
            .is_some_and(|session| full(&session.cookies))
    }

    /// The client that last produced a playable stream goes first: a session
    /// that already knows which one YouTube accepts should not walk the list on
    /// every track, paying a player request and a probe per miss.
    pub(super) fn order(&self) -> Vec<Client> {
        let mut clients = CLIENTS.to_vec();
        let Some(name) = self.cache.client() else {
            return clients;
        };

        if let Some(index) = clients.iter().position(|client| client.name == name) {
            clients[..=index].rotate_right(1);
        }

        clients
    }
}
