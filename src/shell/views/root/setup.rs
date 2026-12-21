use std::collections::{HashMap, HashSet};
use std::sync::Arc;
use std::time::Instant;

use gpui::{AppContext as _, Context, Window};

use crate::catalog::app::Catalog;
use crate::catalog::domain::Source;
use crate::catalog::views::adapters::cover::Covers;
use crate::catalog::views::adapters::youtube::Youtube;
use crate::library::domain::Library;
use crate::player::domain::Repeat;
use crate::player::views::adapters::Player;
use crate::rooms::views::adapters::Rooms;
use crate::settings::views::state::Settings;
use crate::settings::views::storage::Store;
use crate::settings::views::storage::library as cache;
use crate::shared::i18n::{self, t};
use crate::shared::ui::views::design::theme;
use crate::shell::clipboard::Clipboard;
use crate::shell::pages::{ChannelPage, FollowingPage, PlaylistPage, SearchPage, ShelfPage};
use crate::shell::views::layouts::Screen;
use crate::shell::{History, Jobs, Models, Pages, Preview};

use super::*;

impl App {
    pub fn new(window: &mut Window, cx: &mut Context<Self>) -> Self {
        Self::boot(Store::load(), window, cx)
    }

    /// Builds the window over the use cases. The tests hand it a store backed
    /// by a temporary home, so a run never reads or writes the real state.
    pub fn boot(mut store: Store, window: &mut Window, cx: &mut Context<Self>) -> Self {
        if store.spotify_device.is_empty() {
            store.spotify_device = crate::catalog::views::adapters::spotify::device();
        }

        let search_source = if store.spotify.is_some() {
            Source::Spotify
        } else {
            Source::YouTube
        };
        let pages = Pages {
            search: SearchPage {
                source: search_source,
                ..Default::default()
            },
            shelf: ShelfPage {
                filter: store.filters.library.source,
            },
            following: FollowingPage {
                filter: store.filters.following.source,
            },
            playlist: PlaylistPage {
                order: store.filters.playlist.order,
                ..Default::default()
            },
            channel: ChannelPage {
                order: store.filters.channel.order,
                ..Default::default()
            },
        };
        let compact = store.compact;

        let mut player = Player::new(store.volume, store.muted);
        // The saved order is the play order: a shuffled queue is stored already
        // permuted, so it must not be reshuffled on every launch.
        player.queue.replace(store.queue.clone(), store.queue_index);
        player.queue.flag_shuffle(store.shuffle);
        player.repeat = crate::player::app::parse_repeat(&store.repeat).unwrap_or(Repeat::Off);
        player.load_position(store.position);
        if let Some(song) = player.current() {
            player.duration = song.duration as f64;
        }

        let spotify_playlists = store
            .spotify
            .as_ref()
            .map(|token| cache::library(&token.username))
            .unwrap_or_default();

        let mut rooms = Rooms::new(
            store.relay_url.clone(),
            store.relay_token.clone(),
            store.room_code.clone(),
            store.room_password.clone(),
        );
        if let Ok(url) = std::env::var("RELAY_API_URL") {
            let url = url.trim().to_owned();
            if !url.is_empty() {
                rooms.relay = url;
                rooms.token = std::env::var("RELAY_API_TOKEN")
                    .map(|token| token.trim().to_owned())
                    .unwrap_or_default();
                rooms.relay_locked = true;
            }
        }

        if !rooms.relay.trim().is_empty() {
            rooms.schedule_check();
        }
        let rooms = cx.new(|_| rooms);

        // the shelf paints from the last snapshot before the session is even
        // checked, the same page Jota keeps under `youtube/page`
        let youtube_playlists = crate::settings::views::storage::cache::get::<
            Vec<crate::settings::views::storage::cache::wire::Summary>,
        >("youtube/page")
        .map(|summaries| {
            summaries
                .into_iter()
                .map(crate::settings::views::storage::cache::wire::Summary::into_domain)
                .collect()
        })
        .unwrap_or_default();

        let library = cx.new(|_| Library {
            spotify: spotify_playlists,
            youtube: youtube_playlists,
            ..Default::default()
        });
        let catalog = cx.new(|_| Catalog::default());
        let player = cx.new(|_| player);
        let settings = cx.new(|_| Settings::default());

        let seen = cx.entity().downgrade();
        let screen = cx.new(|cx| Screen::new(seen, cx));
        let clock = Arc::new(tokio::sync::Notify::new());

        let mut app = Self {
            route: Route::Home,
            history: History::new(),
            store,
            covers: Covers::new(),
            player,
            preview: Preview::default(),
            jobs: Jobs::new(),
            youtube: Arc::new(Youtube::persisted()),
            http: reqwest::Client::builder()
                .timeout(std::time::Duration::from_secs(20))
                .build()
                .unwrap_or_default(),
            catalog,
            library,
            settings,
            probes: HashSet::new(),
            pages,
            compact,
            revision: 0,
            models: Models::default(),
            selection: Vec::new(),
            anchor: None,
            editor: crate::library::views::track::editor_state::Editor::default(),
            clipboard: Clipboard::default(),
            rooms,
            accent: theme::ACCENT,
            binary: theme::BINARY,
            accent_cover: None,
            toast: None,
            sync_schedule: Default::default(),
            #[cfg(not(target_os = "android"))]
            backup_job: None,
            backup_running: false,
            store_revision: 0,
            cookies_error: None,
            cookies_importing: false,
            updating: false,
            #[cfg(target_os = "android")]
            saf: crate::shared::platform::saf::Saf::new(),
            #[cfg(target_os = "android")]
            pending_saf: None,
            pending_play: None,
            pending_album: None,
            pending_shuffle: None,
            play_token: 0,
            back_at: None,
            focus: cx.focus_handle(),
            fields: HashMap::new(),
            textareas: HashMap::new(),
            scrolls: HashMap::new(),
            panes: HashMap::new(),
            lists: HashMap::new(),
            subscriptions: Vec::new(),
            screen,
            chrome: cx.new(|_| ()),
            menu: None,
            menu_closing: None,
            rooms_ui: Default::default(),
            editor_open: false,
            editor_focus: false,
            editor_slide: Default::default(),
            ui: Default::default(),
            disc_spin: 0.0,
            disc_shown: false,
            disc_at: Instant::now(),
            trimmed_at: None,
            pin_applied: false,
            clock,
        };

        i18n::set(if app.store.locale.is_empty() {
            i18n::Locale::detect()
        } else {
            i18n::Locale::parse(&app.store.locale).unwrap_or(i18n::Locale::En)
        });
        app.settings.update(cx, |settings, _| {
            settings.youtube_applied = app.store.youtube_cookies.clone()
        });
        let applied = app
            .store
            .spotify
            .as_ref()
            .map(|auth| auth.data.clone())
            .unwrap_or_default();
        app.settings
            .update(cx, |settings, _| settings.applied = applied);
        app.youtube.set_session(&app.store.youtube_cookies);
        // Only a session that will play something soon pays the scrape: a fresh
        // home stays offline until the user asks for audio.
        if app.player.read(cx).current().is_some() || app.youtube.signed_in() {
            let youtube = app.youtube.clone();
            app.jobs.run(async move { youtube.warm().await });
        }
        app.refresh_browser(false, cx);
        app.ensure_update(cx);
        if !app.store.youtube_cookies.is_empty() && app.store.youtube_browser.is_empty() {
            app.rescue(cx);
        }

        if let Some(song) = app.player.read(cx).current().cloned() {
            app.identify(&song);
        }

        if app.youtube.signed_in() {
            app.load_youtube_library(cx);
        }

        app.resume_spotify(cx);
        #[cfg(not(target_os = "android"))]
        app.start_backup(crate::settings::views::backup::Job::Auto, cx);

        app.wire(window, cx);
        crate::library::views::pages::playlists::wire(&mut app, window, cx);
        crate::rooms::views::pages::rooms::wire(&mut app, window, cx);
        crate::settings::views::pages::settings::wire(&mut app, window, cx);
        crate::library::views::pages::playlist::wire(&mut app, window, cx);
        crate::library::views::pages::youtube::wire(&mut app, window, cx);

        cx.bind_keys(actions::bindings());
        app.focus.focus(window, cx);

        app.install_painter(cx);
        app.watch_events(cx);
        app.watch_clock(window, cx);
        app
    }

    fn wire(&mut self, window: &mut Window, cx: &mut Context<Self>) {
        self.prepare_fields(window, cx);
        let search = self.field("search", "", "", window, cx);
        self.subscriptions.push(cx.subscribe_in(
            &search,
            window,
            |this, state, event: &gpui_kit::component::input::InputEvent, _, cx| match event {
                gpui_kit::component::input::InputEvent::Change => {
                    this.pages.search.query = state.read(cx).value().to_string();
                    // Only the header clear button reads the draft; the page
                    // under it does not change until the search is submitted.
                    this.notify_shell(cx);
                }
                gpui_kit::component::input::InputEvent::PressEnter { .. } => {
                    if this.menu.is_none() {
                        this.submit_search(cx);
                    }

                    cx.notify();
                }
                _ => {}
            },
        ));
    }

    fn watch_events(&self, cx: &mut Context<Self>) {
        let notify = self.jobs.notify.clone();
        cx.spawn(async move |this, cx| {
            loop {
                notify.notified().await;
                if this
                    .update(cx, |this, cx| {
                        if this.drain_events(cx) {
                            this.paint_page(cx);
                        }
                        cx.notify();
                    })
                    .is_err()
                {
                    break;
                }
            }
        })
        .detach();
    }

    fn watch_clock(&self, window: &Window, cx: &mut Context<Self>) {
        let clock = self.clock.clone();
        let window_handle = window.window_handle();
        cx.spawn(async move |this, cx| {
            let mut idle = 0u32;
            let mut active = false;
            loop {
                let delay = this.update(cx, |this, cx| this.pace(cx)).unwrap_or(IDLE);
                {
                    let timer = cx.background_executor().timer(delay);
                    let wake = clock.notified();
                    futures_util::pin_mut!(timer, wake);
                    futures_util::future::select(timer, wake).await;
                }

                let now_active = window_handle
                    .update(cx, |_, window, _| window.is_window_active())
                    .unwrap_or(false);
                // A paste is plausible when the window comes back, and not
                // before: waiting on a selection owner that never answers
                // freezes the frame, so there is no timer behind this read.
                if now_active
                    && !active
                    && let Ok(item) =
                        window_handle.update(cx, |_, _, app| app.read_from_clipboard())
                    && let Some(text) = item.and_then(|item| item.text())
                {
                    let _ = this.update(cx, |this, cx| {
                        if this.clipboard.detect(&text) {
                            cx.notify();
                        }
                    });
                }

                active = now_active;
                let busy = window_handle
                    .update(cx, |_, window, cx| {
                        this.update(cx, |this, cx| this.tick(window, cx)).ok()
                    })
                    .ok()
                    .flatten();
                let Some(busy) = busy else {
                    break;
                };

                if busy {
                    let _ = this.update(cx, |_, cx| cx.notify());
                }

                idle = if busy { 0 } else { idle + 1 };
                // Two minutes with no frame worth painting: the user is not
                // looking, so the decoded covers and the pages the route left
                // go, and the heap pages go back.
                if idle >= 480 {
                    idle = 0;
                    let _ = this.update(cx, |this, cx| {
                        if !this.store.trim_memory || this.covers.pending() {
                            return;
                        }

                        this.covers.clear();
                        this.trim(cx);
                        crate::shared::platform::memory::trim();
                        cx.notify();
                    });
                }
            }
        })
        .detach();
    }

    pub fn submit_search(&mut self, cx: &mut Context<Self>) {
        let query = self.pages.search.query.trim().to_owned();
        if query.is_empty() {
            return;
        }

        if self.live_source() == Source::Spotify {
            self.catalog_search(query, cx);
        } else {
            self.search(query, cx);
        }
    }
}

impl App {
    /// The source the next search runs on. A stored account makes the chosen
    /// switch authoritative even while the session connects, so a search typed
    /// during startup is not silently answered by YouTube.
    pub fn live_source(&self) -> Source {
        crate::catalog::app::chosen_source(self.store.spotify.is_some(), self.pages.search.source)
    }
}

impl App {
    pub fn toggle_pin(&mut self, window: &mut gpui::Window) {
        let on = !self.store.always_on_top;

        if crate::shared::platform::pin::deferred() {
            if !crate::shared::platform::pin::restart() {
                self.notify(t("This session does not let a window stay on top."));
                return;
            }

            self.store.always_on_top = on;
            self.save_store();
            window.remove_window();
            return;
        }

        if !crate::shared::platform::pin::pinnable() || !crate::shared::platform::pin::set(on) {
            self.notify(t("This session does not let a window stay on top."));
            return;
        }

        self.store.always_on_top = on;
        self.save_store();
    }
}
