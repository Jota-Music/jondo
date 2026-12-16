use gpui::{AnyElement, Context, IntoElement, ParentElement, Styled, Window, div, px};
use gpui_kit::component::input::InputEvent;

use crate::catalog::domain::Source;
use crate::library::views::track::{actions, list, row as track_row};
use crate::shared::i18n::{self, t};
use crate::shared::ui::views::components::{
    hint::{self, Hint},
    loading,
};

use crate::shared::ui::views::design::icons;
use crate::shared::ui::views::design::theme;
use crate::shell::Route;
use crate::shell::views::App;
use crate::shell::views::menu;
use crate::shell::views::page::{self, Header, Play};
use crate::shell::views::toolbar::{self, Toolbar};

use crate::library::views::playlist::title;

fn bar(app: &mut App, window: &mut Window, cx: &mut Context<App>) -> AnyElement {
    let id = match app.route.clone() {
        Route::Playlist(id) => id,
        _ => String::new(),
    };

    let query = app.pages.playlist.query.clone();
    let refreshing = app.catalog.read(cx).playlists.loading(&id);
    toolbar::show(
        app,
        window,
        cx,
        Toolbar {
            id: "playlist",
            field: "playlist-search",
            placeholder: t("Search in playlist"),
            query,
            refreshing,
            origin: "playlist-order",
            order: app.pages.playlist.order.label().to_owned(),
            items: menu::playlist_order(app.pages.playlist.order),
            clear: Box::new(cx.listener(|this, _: &gpui::ClickEvent, window, cx| {
                this.pages.playlist.query.clear();
                this.set_field("playlist-search", "", window, cx);
                cx.notify();
            })),
            reload: Box::new(cx.listener(move |this, _: &gpui::ClickEvent, _, cx| {
                this.reload_playlist(&id, cx);
                cx.notify();
            })),
        },
    )
    .into_any_element()
}

/// A playlist collection in either of the two shapes the library and the search
/// results already use: cards or rows. The caller owns the toolbar and the panel.
pub fn show(app: &mut App, window: &mut Window, cx: &mut Context<App>) -> AnyElement {
    let Route::Playlist(id) = app.route.clone() else {
        return div().into_any_element();
    };

    let Some(playlist) = app.view(&id, cx) else {
        if app.catalog.read(cx).playlists.loading(&id) {
            return skeleton(app, window, cx);
        }

        return missing(cx, &id);
    };

    let table = app.rows(&playlist.id, cx);
    let empty = table.full.is_empty();
    if playlist.loading && empty {
        return skeleton(app, window, cx);
    }

    let playable = table.songs.iter().any(|song| !song.broken);
    let count = playlist.track_count;
    let tracks = i18n::count(count as usize, "1 track", "{count} tracks");

    let title = title(&playlist);
    let link = playlist
        .owner
        .clone()
        .filter(|owner| !owner.is_empty())
        .and_then(|owner| {
            let owner_id = playlist.owner_id.clone();
            let route = match playlist.source {
                Source::Spotify => Route::User(crate::catalog::domain::id::user(&owner)),
                Source::YouTube => Route::Channel(crate::catalog::domain::id::channel(&owner_id?)),
                Source::Local => return None,
            };

            Some((owner, route))
        });
    let save =
        (!playlist.is_local() && !playlist.liked() && !playlist.radio()).then(|| playlist.clone());
    let menu_id = playlist.id.clone();
    let play_id = playlist.id.clone();
    let header = page::show(
        app,
        cx,
        Header {
            cover: playlist.cover.as_deref(),
            covers: &playlist.covers,
            radius: 6.0,
            title: &title,
            subtitle: Some(tracks),
            link,
            save,
            follow: None,
            play: Some(Play::list(
                app,
                cx,
                &table.full,
                playable,
                Box::new(cx.listener(move |this, _: &gpui::ClickEvent, _, cx| {
                    this.toggle_playlist(&play_id, cx);
                    cx.notify();
                })),
            )),
            extra: None,
            actions: Some(Box::new(move |this: &App, cx: &gpui::App| {
                this.view(&menu_id, cx)
                    .map(|playlist| actions::playlist(this, &playlist, cx))
                    .unwrap_or_default()
            })),
        },
    );

    let spinner = playlist.loading && table.full.is_empty();
    let body = if spinner {
        loading::rows()
    } else if table.full.is_empty() {
        page::panel(hint::muted(t("No songs")))
    } else {
        page::panel(list::show(
            app,
            cx,
            list::List {
                key: format!("playlist:{}", playlist.id),
                id: "playlist-scroll",
                table: table.clone(),
                playlist: Some(playlist.id.clone()),
                removable: playlist.is_local(),
                shape: track_row::Shape::Song,
                focus: true,
            },
        ))
    };

    let controls = bar(app, window, cx);

    div()
        .size_full()
        .flex()
        .flex_col()
        .gap(px(16.0))
        .child(header)
        .child(controls)
        .child(body)
        .into_any_element()
}

/// The page before its data lands: the header boxes shimmer, the toolbar is
/// already in place (its reload button spins where it will always sit) and the
/// list keeps the frame the rows will fill.
fn skeleton(app: &mut App, window: &mut Window, cx: &mut Context<App>) -> AnyElement {
    div()
        .size_full()
        .flex()
        .flex_col()
        .gap(px(16.0))
        .child(page::pending(64.0, 6.0))
        .child(bar(app, window, cx))
        .child(loading::rows())
        .into_any_element()
}

fn missing(cx: &mut Context<App>, id: &str) -> AnyElement {
    let radio = id.starts_with("spotify:radio:");
    hint::hint(
        Hint {
            icon: icons::CIRCLE_ALERT,
            tint: theme::AMBER,
            title: if radio {
                t("Radio unavailable")
            } else {
                t("Playlist not found")
            },
            body: if radio {
                t("Spotify could not build this radio. Try again.")
            } else {
                t("This playlist is no longer in your library.")
            },
            steps: &[],
        },
        Some(hint::action(
            "missing-home",
            t("Back to playlists"),
            None,
            cx.listener(|this, _: &gpui::ClickEvent, _, cx| {
                this.open(Route::Home, cx);
                cx.notify();
            }),
        )),
    )
    .into_any_element()
}

pub fn wire(app: &mut App, window: &mut Window, cx: &mut Context<App>) {
    let field = app.field("playlist-search", "", t("Search in playlist"), window, cx);
    app.subscriptions.push(cx.subscribe_in(
        &field,
        window,
        |this, state, event: &InputEvent, _, cx| {
            if matches!(event, InputEvent::Change) {
                this.pages.playlist.query = state.read(cx).value().to_string();
                cx.notify();
            }
        },
    ));
}

#[cfg(test)]
#[path = "page.test.rs"]
mod tests;
