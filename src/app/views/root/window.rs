use std::collections::{HashMap, HashSet};
use std::sync::Arc;
use std::time::{Duration, Instant};

use gpui::{
    Context, Entity, FocusHandle, Rgba, ScrollHandle, Subscription, UniformListScrollHandle,
};
use gpui_kit::component::input::{InputState, TextareaState};

use crate::app::clipboard::Clipboard;
use crate::app::views::layouts::Screen;
use crate::app::views::menu::Menu;
use crate::app::views::track::editor::Slide;
use crate::music::app::Catalog;
use crate::music::app::Library;
use crate::music::app::Player;
use crate::music::app::Rooms;
use crate::music::app::track::Editor;
use crate::music::cover::Covers;
use crate::music::views::rooms::State as RoomsState;
use crate::music::youtube::Youtube;
use crate::settings::Settings;
use crate::shared::storage::Store;

use crate::app::{History, Jobs, Models, Pages, Preview, Toast};

use super::ui::UiState;
use crate::app::Route;

use super::motion;

/// One frame per display refresh while something moves.
pub(crate) const FRAME: Duration = Duration::from_millis(16);
/// The playback clock while the vinyl is on screen: the disc steps a little
/// under ten times a second, so painting faster only rebuilds the same frame.
pub(crate) const CLOCK: Duration = Duration::from_millis(96);
/// How often loaded covers are looked for while none of them is on screen.
/// The poll only paints when one actually arrived.
pub(crate) const COVER: Duration = Duration::from_millis(100);
/// How long the idle clock sleeps between looks at the app.
pub(crate) const IDLE: Duration = Duration::from_millis(250);
/// The least time between two heap trims. malloc_trim walks every arena, so it
/// is a hitch, not a free call: two seconds keeps it off the scroll path.
pub(crate) const TRIM_GAP: Duration = Duration::from_secs(2);
pub(crate) const SPIN_PERIOD: f32 = 120.0;

/// The window: the use cases and their data, plus everything that belongs to
/// the frame — focus, input and scroll handles, open sheets, drags and the
/// animation clock. The fields above the view block answer what the product
/// does; the rest answers what is on screen.
pub struct App {
    pub(crate) route: Route,
    pub(crate) history: History,
    pub(crate) store: Store,
    pub(crate) covers: Covers,
    pub(crate) player: Entity<Player>,
    pub(crate) preview: Preview,
    pub(crate) jobs: Jobs,
    pub(crate) youtube: Arc<Youtube>,
    pub(crate) http: reqwest::Client,
    pub(crate) catalog: Entity<Catalog>,
    pub(crate) library: Entity<Library>,
    pub(crate) settings: Entity<Settings>,
    pub(crate) probes: HashSet<String>,
    pub(crate) pages: Pages,
    pub(crate) compact: bool,
    /// Bumped whenever the library changes, so the views rebuild what they
    /// cache from it.
    pub(crate) revision: u64,
    pub(crate) models: Models,
    pub(crate) selection: Vec<String>,
    pub(crate) anchor: Option<usize>,
    pub(crate) editor: Editor,
    pub(crate) clipboard: Clipboard,
    pub(crate) rooms: Entity<Rooms>,
    pub(crate) accent: Rgba,
    pub(crate) binary: Rgba,
    pub(crate) accent_cover: Option<String>,
    pub(crate) toast: Option<Toast>,
    pub(crate) sync_first: Option<Instant>,
    pub(crate) sync_armed: Option<Instant>,
    pub(crate) sync_watch: Option<Instant>,
    /// A background backup owns the store snapshot until it answers.
    pub(crate) backup_running: bool,
    /// The pass in flight, so the panel can tell a save the user asked for
    /// from the automatic one.
    #[cfg(not(target_os = "android"))]
    pub(crate) backup_job: Option<crate::settings::app::backup::Job>,
    /// Bumped on every save, so a stale backup result is discarded.
    pub(crate) store_revision: u64,
    pub(crate) cookies_error: Option<String>,
    pub(crate) cookies_importing: bool,
    pub(crate) updating: bool,
    #[cfg(target_os = "android")]
    pub(crate) saf: crate::shared::platform::saf::Saf,
    #[cfg(target_os = "android")]
    pub(crate) pending_saf: Option<crate::app::PendingSaf>,
    pub(crate) pending_play: Option<String>,
    pub(crate) pending_album: Option<String>,
    pub(crate) pending_shuffle: Option<String>,
    pub(crate) play_token: u64,
    /// The last press of the back control, so a second one inside the window
    /// walks back instead of restarting again.
    pub(crate) back_at: Option<Instant>,
    pub(crate) focus: FocusHandle,
    pub(crate) fields: HashMap<&'static str, Entity<InputState>>,
    pub(crate) textareas: HashMap<&'static str, Entity<TextareaState>>,
    pub(crate) scrolls: HashMap<String, UniformListScrollHandle>,
    pub(crate) panes: HashMap<String, ScrollHandle>,
    pub(crate) lists: HashMap<String, gpui::ListState>,
    pub(crate) subscriptions: Vec<Subscription>,
    /// The route page, kept as a view so a moving overlay does not rebuild it.
    pub(crate) screen: Entity<Screen>,
    /// The open context menu and the frame it started closing on.
    pub(crate) menu: Option<Menu>,
    pub(crate) menu_closing: Option<(u64, Instant)>,
    pub(crate) rooms_ui: RoomsState,
    pub(crate) editor_open: bool,
    pub(crate) editor_focus: bool,
    pub(crate) editor_slide: Slide,
    pub(crate) ui: UiState,
    pub(crate) disc_spin: f32,
    /// Whether the vinyl is on screen, so the clock only runs the disc rate
    /// when there is a disc to turn.
    pub(crate) disc_shown: bool,
    pub(crate) disc_at: Instant,
    /// When the heap last went back to the kernel, so a fast scroll that evicts
    /// a batch per frame trims once every couple of seconds instead of every
    /// frame.
    pub(crate) trimmed_at: Option<Instant>,
    pub(crate) pin_applied: bool,
    /// Wakes the clock out of its idle sleep when motion starts, so the first
    /// animation frame does not wait for the next idle look.
    pub(crate) clock: Arc<tokio::sync::Notify>,
}

impl App {
    /// Repaints only the route page. A filter, a query or a selection change
    /// does not need the header, the nav or the bar to be rebuilt.
    pub(crate) fn paint_page(&self, cx: &mut Context<Self>) {
        self.screen.update(cx, |_, cx| cx.notify());
    }

    /// Repaints the shell and keeps the cached page: a menu, a sheet, a toast
    /// or a hover on the chrome does not change what the route renders.
    pub(crate) fn notify_shell(&self, cx: &mut Context<Self>) {
        motion::note();
        cx.notify();
    }

    pub fn notify(&mut self, text: impl Into<String>) {
        self.toast = Some(Toast {
            text: text.into(),
            error: false,
            at: std::time::Instant::now(),
        });
    }

    pub fn fail(&mut self, text: impl Into<String>) {
        self.toast = Some(Toast {
            text: text.into(),
            error: true,
            at: std::time::Instant::now(),
        });
    }

    /// Routes every pointer-driven repaint to the narrowest owner. The shell
    /// installs it once; views never reach for `Window::refresh`, which
    /// ignores the cached page and rebuilds the whole tree.
    pub(crate) fn install_painter(&self, cx: &mut Context<Self>) {
        let app = cx.entity().downgrade();
        crate::shared::ui::views::components::paint::install(move |scope, cx| {
            // A hover handler declared with `cx.listener` already borrows the
            // app. Deferring lands after that borrow is released instead of
            // asking GPUI to update the same entity twice.
            let app = app.clone();
            cx.defer(move |cx| {
                let _ = app.update(cx, |this, cx| match scope {
                    crate::shared::ui::views::components::paint::Scope::Page => {
                        this.paint_page(cx);
                    }
                    crate::shared::ui::views::components::paint::Scope::Both => cx.notify(),
                    crate::shared::ui::views::components::paint::Scope::App => {
                        this.notify_shell(cx);
                    }
                });
            });
        });
    }
}
