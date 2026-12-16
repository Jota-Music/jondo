use std::time::Instant;

use crate::shell::domain::Route;
use crate::shell::domain::link::Target;
use gpui::{Context, Window};

use super::*;

impl App {
    pub fn open(&mut self, route: Route, cx: &mut Context<Self>) {
        self.close_player();
        self.close_queue();
        self.clear_selection();
        self.navigate(route, cx);
        self.sync_route();
        self.paint_page(cx);
    }

    pub fn back(&mut self, cx: &mut Context<Self>) {
        if self.route_back(cx) {
            self.clear_selection();
            self.sync_route();
            self.paint_page(cx);
        }
    }

    pub fn forward(&mut self, cx: &mut Context<Self>) {
        if self.route_forward(cx) {
            self.clear_selection();
            self.sync_route();
            self.paint_page(cx);
        }
    }

    /// Puts the page's own controls back in step with the route it landed on:
    /// a channel starts on its video tab, a search restores the query it ran.
    pub(super) fn sync_route(&mut self) {
        match self.route.clone() {
            Route::Channel(_) => {
                self.ui.channel_tab = "videos".to_owned();
                self.pages.channel.query.clear();
                self.ui.channel_reset = true;
            }
            Route::Search(query) => {
                self.pages.search.query = query.clone();
                self.ui.search_open = true;
                self.ui.search_closing = None;
                self.ui.search_box = Some(query);
            }
            Route::Catalog(_, query) => {
                self.pages.search.query = query;
            }
            _ => {}
        }
    }

    pub fn open_player(&mut self) {
        self.ui.player_open = true;
        self.ui.player_closing = None;
        self.close_queue();
    }

    pub fn close_player(&mut self) {
        if self.ui.player_open {
            self.ui.player_open = false;
            self.ui.player_closing = Some(Instant::now());
        }
    }

    pub fn close_menu(&mut self) {
        if let Some(menu) = &self.menu
            && self.menu_closing.is_none()
        {
            self.menu_closing = Some((menu.stamp, Instant::now()));
        }
    }

    /// Opens a modal sheet. One that is still leaving must not take the new one
    /// with it, and the focus pulse belongs to the one that just opened.
    pub(crate) fn open_modal(&mut self) {
        self.ui.closing = None;
        self.ui.dialog_at = Some(Instant::now());
    }

    /// The click that opens a route and repaints the shell, for a row or pill
    /// whose whole surface is the link.
    pub fn opening(
        route: Route,
    ) -> impl Fn(&mut App, &gpui::ClickEvent, &mut Window, &mut Context<App>) + 'static {
        move |this, _, _, cx| {
            this.open(route.clone(), cx);
            cx.notify();
        }
    }

    /// Opens the sheet that creates a local playlist, on an empty name.
    pub fn open_create(&mut self, window: &mut Window, cx: &mut Context<Self>) {
        self.open_modal();
        self.ui.create_open = true;
        self.set_field("create", "", window, cx);
        cx.notify();
    }

    pub fn close_editor(&mut self, cx: &mut Context<Self>) {
        self.stop_preview(cx);
        if self.ui.closing.is_none() {
            self.ui.closing = Some(Instant::now());
        }
    }

    pub fn open_queue(&mut self, cx: &gpui::App) {
        self.clear_selection();
        let at = self.player.read(cx).queue.at;
        self.ui.queue_open = true;
        self.ui.queue_closing = None;
        self.scroll("queue")
            .scroll_to_item(at.saturating_sub(1), gpui::ScrollStrategy::Top);
        self.close_player();
    }

    pub fn close_queue(&mut self) {
        if self.ui.queue_open {
            self.clear_selection();
            self.ui.queue_open = false;
            self.ui.queue_closing = Some(Instant::now());
            self.ui.drag_queue_from = None;
            self.ui.drag_queue_to = None;
            self.ui.pressed_queue = None;
            if self.ui.reorder == Some(Reorder::Queue) {
                self.ui.reorder = None;
                self.ui.drag_pointer = None;
                self.ui.drag_scroll = false;
            }
        }
    }

    pub fn open_search(&mut self) {
        self.ui.search_open = true;
    }

    pub fn open_clipboard(&mut self, cx: &mut Context<Self>) {
        if !self.clipboard.busy
            && let Some(target) = self
                .clipboard
                .pending
                .as_ref()
                .map(|link| link.target.clone())
        {
            match target {
                Target::Route(route) => {
                    self.clipboard.pending = None;
                    self.navigate(route, cx);
                }
                Target::Room { code, password } => {
                    self.clipboard.pending = None;
                    self.draft(code, password, cx);
                    self.navigate(Route::Rooms, cx);
                }
                Target::Song(id) => self.play_clipboard(id, cx),
            }
        }

        self.sync_route();
        self.paint_page(cx);
    }
}
