use gpui::prelude::FluentBuilder as _;
use gpui::{AnyElement, Context, IntoElement, ParentElement, Styled, div, px};

use crate::library::views::track::list;
use crate::shared::i18n::t;
use crate::shared::ui::views::components::{hint, loading, text};
use crate::shared::ui::views::design::theme;
use crate::shell::views::App;
use crate::shell::views::page;
use crate::shell::{Route, SearchType};

pub fn show(app: &mut App, cx: &mut Context<App>) -> AnyElement {
    let Route::Catalog(kind, query) = app.route.clone() else {
        return div().into_any_element();
    };

    if kind != SearchType::Track {
        return div()
            .size_full()
            .flex()
            .flex_col()
            .child(page::panel(
                div()
                    .size_full()
                    .when(crate::shared::ui::views::components::narrow(), |body| {
                        body.px(px(12.0)).pt(px(16.0))
                    })
                    .when(!crate::shared::ui::views::components::narrow(), |body| {
                        body.p(px(16.0))
                    })
                    .child(text::text(
                    t("Spotify only opens a {} from a link, URI or ID. Paste one, or search by name under another type.")
                        .replace("{}", kind.label()),
                    14.0,
                    theme::FAINT,
                )),
            ))
            .into_any_element();
    }

    let header = div()
        .w_full()
        .flex()
        .items_center()
        .justify_center()
        // The rows under it carry the page's 12 on a phone, so the query does.
        .px(px(if crate::shared::ui::views::components::narrow() {
            12.0
        } else {
            4.0
        }))
        .pt(px(8.0))
        .pb(px(8.0))
        .child(text::truncated(
            query.clone(),
            16.0,
            theme::TEXT,
            theme::Weight::SemiBold,
        ));

    let body = if app.catalog.read(cx).search.loading {
        div()
            .py(px(24.0))
            .child(loading::spinner())
            .into_any_element()
    } else if let Some(error) = app.catalog.read(cx).search.error.clone() {
        div()
            .child(text::text(error, 13.0, theme::DANGER))
            .into_any_element()
    } else if app.catalog.read(cx).search.value.is_none() {
        hint::plain(t("No results")).into_any_element()
    } else {
        let table = app.catalog_rows(cx);
        if table.full.is_empty() {
            hint::plain(t("No results")).into_any_element()
        } else {
            list::show(
                app,
                cx,
                list::List::songs(format!("catalog:{query}"), "catalog-tracks", table.clone()),
            )
            .into_any_element()
        }
    };

    div()
        .size_full()
        .flex()
        .flex_col()
        .child(page::panel(
            div()
                .size_full()
                .flex()
                .flex_col()
                .child(header)
                .child(body),
        ))
        .into_any_element()
}
