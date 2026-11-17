use gpui::prelude::FluentBuilder as _;
use gpui::{
    App, Context, Div, ParentElement, Stateful, StatefulInteractiveElement, Styled, Window, div,
};

use crate::shared::i18n::t;
use crate::shared::ui::views::components::hover;
use crate::shared::ui::views::components::paint::Scope as PaintScope;
use crate::shared::ui::views::components::tab::{self, Tab};
use crate::shared::ui::views::components::tip::tip;
use crate::shared::ui::views::design::icons;
use crate::shared::ui::views::design::theme;
use crate::shell::app::{Filter, Jondo};

use super::{Scope, filter, set_filter};

pub(super) fn controls(
    app: &mut Jondo,
    cx: &mut Context<Jondo>,
    narrow: bool,
    scope: Scope,
) -> Div {
    let height = if narrow { 40.0 } else { 32.0 };
    let filter = filter(app, scope);
    let mut sources = div()
        .flex()
        .rounded(theme::unit(6.0))
        .border_1()
        .border_color(theme::BORDER)
        .bg(theme::SURFACE)
        .child(segment(
            "filter-all",
            icons::Icon::Asterisk,
            if narrow { 20.0 } else { 16.0 },
            filter == Filter::All,
            false,
            height,
            None,
            cx.listener(move |app, _: &gpui::ClickEvent, _, cx| {
                set_filter(app, scope, Filter::All, cx);
                cx.notify();
            }),
        ))
        .child(segment(
            "filter-youtube",
            icons::Icon::YouTube,
            if narrow { 20.0 } else { 16.0 },
            filter == Filter::YouTube,
            true,
            height,
            None,
            cx.listener(move |app, _: &gpui::ClickEvent, _, cx| {
                set_filter(app, scope, Filter::YouTube, cx);
                cx.notify();
            }),
        ))
        .child(segment(
            "filter-spotify",
            icons::Icon::Spotify,
            if narrow { 18.0 } else { 14.0 },
            filter == Filter::Spotify,
            true,
            height,
            None,
            cx.listener(move |app, _: &gpui::ClickEvent, _, cx| {
                set_filter(app, scope, Filter::Spotify, cx);
                cx.notify();
            }),
        ));
    if scope == Scope::Library {
        sources = sources.child(segment(
            "filter-local",
            icons::LIBRARY,
            if narrow { 18.0 } else { 14.0 },
            filter == Filter::Local,
            true,
            height,
            Some(t("Local playlists")),
            cx.listener(move |app, _: &gpui::ClickEvent, _, cx| {
                set_filter(app, scope, Filter::Local, cx);
                cx.notify();
            }),
        ));
    }

    div()
        .flex()
        .items_center()
        .gap(theme::unit(8.0))
        .child(sources)
        .when(scope == Scope::Library && filter == Filter::Local, |row| {
            row.child(
                hover::hover_in(
                    PaintScope::Page,
                    "new-playlist",
                    true,
                    move |fade| {
                        div()
                            .w(theme::unit(height))
                            .h(theme::unit(height))
                            .flex()
                            .items_center()
                            .justify_center()
                            .rounded(theme::unit(6.0))
                            .child(icons::icon(
                                icons::PLUS,
                                18.0,
                                theme::mix(theme::MUTED, theme::TEXT, fade),
                            ))
                    },
                    cx.listener(|app, _: &gpui::ClickEvent, window, cx| {
                        app.open_modal();
                        app.ui.create_open = true;
                        app.set_field("create", "", window, cx);
                        cx.notify();
                    }),
                )
                .tooltip(tip(t("New playlist"))),
            )
        })
}

#[allow(clippy::too_many_arguments)]
pub(super) fn segment(
    id: &'static str,
    icon: icons::Icon,
    size: f32,
    active: bool,
    divider: bool,
    height: f32,
    label: Option<&'static str>,
    on_click: impl Fn(&gpui::ClickEvent, &mut Window, &mut App) + 'static,
) -> Stateful<Div> {
    tab::icon(
        Tab {
            id: id.into(),
            icon,
            size,
            active,
            height,
            radius: 0.0,
            divider,
            label,
        },
        on_click,
    )
}
