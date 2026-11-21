use gpui::prelude::FluentBuilder as _;
use gpui::{
    Context, Div, ParentElement, Stateful, StatefulInteractiveElement, Styled, Window, div, px,
};

use crate::app::Filter;
use crate::app::views::App;
use crate::shared::i18n::t;
use crate::shared::ui::views::components::hover;
use crate::shared::ui::views::components::paint::Scope as PaintScope;
use crate::shared::ui::views::components::tab::{self, Tab};
use crate::shared::ui::views::components::tip::tip;
use crate::shared::ui::views::design::icons;
use crate::shared::ui::views::design::theme;

use super::{Scope, filter, set_filter};

pub(crate) fn controls(app: &mut App, cx: &mut Context<App>, narrow: bool, scope: Scope) -> Div {
    let height = if narrow { 40.0 } else { 32.0 };
    let filter = filter(app, scope);
    let mut sources = div()
        .flex()
        .rounded(px(6.0))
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
            cx.listener(move |this, _: &gpui::ClickEvent, _, cx| {
                set_filter(this, scope, Filter::All, cx);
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
            cx.listener(move |this, _: &gpui::ClickEvent, _, cx| {
                set_filter(this, scope, Filter::YouTube, cx);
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
            cx.listener(move |this, _: &gpui::ClickEvent, _, cx| {
                set_filter(this, scope, Filter::Spotify, cx);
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
            cx.listener(move |this, _: &gpui::ClickEvent, _, cx| {
                set_filter(this, scope, Filter::Local, cx);
                cx.notify();
            }),
        ));
    }

    div()
        .flex()
        .items_center()
        .gap(px(8.0))
        .child(sources)
        .when(scope == Scope::Library && filter == Filter::Local, |row| {
            row.child(
                hover::hover_in(
                    PaintScope::Page,
                    "new-playlist",
                    true,
                    move |fade| {
                        div()
                            .w(px(height))
                            .h(px(height))
                            .flex()
                            .items_center()
                            .justify_center()
                            .rounded(px(6.0))
                            .child(icons::icon(
                                icons::PLUS,
                                18.0,
                                theme::mix(theme::MUTED, theme::TEXT, fade),
                            ))
                    },
                    cx.listener(|this, _: &gpui::ClickEvent, window, cx| {
                        this.open_modal();
                        this.ui.create_open = true;
                        this.set_field("create", "", window, cx);
                        cx.notify();
                    }),
                )
                .tooltip(tip(t("New playlist"))),
            )
        })
}

#[allow(clippy::too_many_arguments)]
pub(crate) fn segment(
    id: &'static str,
    icon: icons::Icon,
    size: f32,
    active: bool,
    divider: bool,
    height: f32,
    label: Option<&'static str>,
    on_click: impl Fn(&gpui::ClickEvent, &mut Window, &mut gpui::App) + 'static,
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
