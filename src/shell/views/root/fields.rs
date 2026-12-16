use gpui::{
    AppContext as _, Context, Entity, Focusable as _, ScrollHandle, UniformListScrollHandle,
    Window, px,
};
use gpui_kit::component::input::{InputState, TextareaState};

use crate::shared::i18n::t;

use super::*;

impl App {
    pub fn field(
        &mut self,
        key: &'static str,
        value: &str,
        placeholder: &str,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) -> Entity<InputState> {
        if let Some(entity) = self.fields.get(key).cloned() {
            return entity;
        }

        let entity = cx.new(|cx| InputState::new(window, cx).placeholder(placeholder.to_owned()));
        if !value.is_empty() {
            entity.update(cx, |state, cx| {
                state.set_value(value.to_owned(), window, cx)
            });
        }

        self.fields.insert(key, entity.clone());
        entity
    }

    /// The search placeholder names the current source and search type, and
    /// both change from event handlers: render never syncs it.
    pub(crate) fn refresh_search_placeholder(
        &mut self,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) {
        let placeholder = crate::shell::views::header::placeholder(self);
        if let Some(entity) = self.fields.get("search").cloned()
            && entity.read(cx).presentation().placeholder().as_str() != placeholder
        {
            entity.update(cx, |state, cx| {
                state.set_placeholder(placeholder.to_owned(), window, cx)
            });
        }
    }

    /// Focuses the search field from the action that opened or changed it,
    /// never from `render`.
    pub fn focus_search(&self, window: &mut Window, cx: &mut Context<Self>) {
        if let Some(input) = self.fields.get("search") {
            input.update(cx, |state, cx| state.focus_handle(cx).focus(window, cx));
        }
    }

    pub fn secret(
        &mut self,
        key: &'static str,
        value: &str,
        placeholder: &str,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) -> Entity<InputState> {
        if let Some(entity) = self.fields.get(key) {
            return entity.clone();
        }

        let entity = cx.new(|cx| InputState::new(window, cx).placeholder(placeholder.to_owned()));
        if !value.is_empty() {
            entity.update(cx, |state, cx| {
                state.set_value(value.to_owned(), window, cx)
            });
        }

        entity.update(cx, |state, cx| state.set_masked(true, window, cx));
        self.fields.insert(key, entity.clone());
        entity
    }

    pub fn cookies_area(
        &mut self,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) -> Entity<TextareaState> {
        if let Some(entity) = self.textareas.get("cookies") {
            return entity.clone();
        }

        let entity = cx.new(|cx| {
            TextareaState::new(window, cx).placeholder(
                t("Paste cookies (must include SAPISID) or a cookies.txt export").to_owned(),
            )
        });
        self.subscriptions.push(cx.subscribe_in(
            &entity,
            window,
            |this, state, event: &gpui_kit::component::input::InputEvent, _, cx| {
                if matches!(event, gpui_kit::component::input::InputEvent::Change) {
                    this.ui.cookies_draft = state.read(cx).value().to_string();
                    cx.notify();
                }
            },
        ));
        self.textareas.insert("cookies", entity.clone());
        entity
    }

    pub fn scroll(&mut self, key: impl Into<String>) -> UniformListScrollHandle {
        self.scrolls.entry(key.into()).or_default().clone()
    }

    pub fn pane(&mut self, key: impl Into<String>) -> ScrollHandle {
        self.panes.entry(key.into()).or_default().clone()
    }

    /// A variable-height list page: only the items under the viewport are
    /// built, so scrolling it does not rebuild the whole page.
    pub fn list(&mut self, key: impl Into<String>, count: usize) -> gpui::ListState {
        self.lists
            .entry(key.into())
            .or_insert_with(|| gpui::ListState::new(count, gpui::ListAlignment::Top, px(64.0)))
            .clone()
    }

    pub fn value(&self, key: &str, cx: &gpui::App) -> String {
        self.fields
            .get(key)
            .map(|entity| entity.read(cx).value().to_string())
            .unwrap_or_default()
    }

    pub fn set_field(
        &mut self,
        key: &str,
        value: &str,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) {
        if let Some(entity) = self.fields.get(key).cloned() {
            entity.update(cx, |state, cx| {
                state.set_value(value.to_owned(), window, cx)
            });
        }
    }

    /// Every input the render tree reads exists before the first frame. A view
    /// that creates an entity while it renders mutates retained state mid-frame.
    pub(super) fn prepare_fields(&mut self, window: &mut Window, cx: &mut Context<Self>) {
        let search = crate::shell::views::header::placeholder(self);
        let code = self.rooms.read(cx).draft_code.clone();
        let password = self.rooms.read(cx).draft_password.clone();
        let relay = self.rooms.read(cx).relay.clone();
        let token = self.rooms.read(cx).token.clone();
        let pass = self.store.session_pass.clone();

        self.field("search", "", &search, window, cx);
        self.field("playlist-search", "", t("Search in playlist"), window, cx);
        self.field("channel-search", "", t("Search in channel"), window, cx);
        self.field("create", "", t("Playlist name"), window, cx);
        self.field("rename", "", t("Playlist name"), window, cx);
        self.field("picker-name", "", t("Playlist name"), window, cx);
        self.field("room-code", &code, "party-42", window, cx);
        self.field("youtube-link", "", t("ID or URL"), window, cx);
        self.field(
            "youtube-search",
            "",
            t("Song, artist or link..."),
            window,
            cx,
        );
        self.field("relay-url", &relay, "relay.example.com", window, cx);

        self.secret("room-password", &password, t("Room password"), window, cx);
        self.secret("relay-token", &token, "", window, cx);
        self.secret(
            "session-pass",
            &pass,
            t("Same pass on every device"),
            window,
            cx,
        );

        self.cookies_area(window, cx);
    }
}
