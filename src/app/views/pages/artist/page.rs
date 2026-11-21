use std::rc::Rc;

use gpui::{AnyElement, Context, IntoElement, ParentElement, Styled, Window, div, px};

use crate::app::Route;
use crate::app::views::App;
use crate::app::views::menu::Item;
use crate::app::views::page::{self, Header, Play};
use crate::app::views::track::{actions, list, row};
use crate::music::domain::{Album, Follow, FollowKind};
use crate::shared::i18n::{self, t};
use crate::shared::ui::views::components::{grid, hint, loading, scroll};
use crate::shared::ui::views::design::icons;
use crate::shared::ui::views::design::theme;

use super::rows::{list_row, tile};
use super::tabs::{count_of, group_of, groups_of, selected, tabs};

/// The artist before its data lands: the header keeps its frame, and the
/// content stays on the same block loader the rest of the app uses. A section
/// whose data is still on its way stays disabled until it can be opened.
fn skeleton(app: &mut App, window: &mut Window, cx: &mut Context<App>, id: &str) -> AnyElement {
    let groups = groups_of(&[]);
    let selected = selected(app, &groups);
    let header = page::pending(64.0, 6.0).child(page::pending_action(icons::icon(
        icons::HEART,
        18.0,
        theme::ZINC_700,
    )));
    let tabs = tabs(app, cx, window, id, &[], &groups, &selected);
    let content = if selected == "tracks" {
        loading::rows()
    } else {
        page::panel(loading::spinner())
    };

    div()
        .size_full()
        .flex()
        .flex_col()
        .gap(px(16.0))
        .child(header)
        .child(tabs)
        .child(content)
        .into_any_element()
}

pub fn show(app: &mut App, window: &mut Window, cx: &mut Context<App>) -> AnyElement {
    let Route::Artist(id) = app.route.clone() else {
        return div().into_any_element();
    };

    let Some(artist) = app.artist(&id, cx) else {
        if app.catalog.read(cx).artists.loading(&id) {
            return skeleton(app, window, cx, &id);
        }

        return hint::plain(t("Artist not found")).into_any_element();
    };

    let artist_id = artist.id.clone();
    let artist_name = artist.name.clone();
    let artist_image = artist.image.clone();
    let followers = artist.followers;
    let albums = artist.albums.clone();
    let groups = groups_of(&albums);
    let table = app.artist_rows(&id, cx);
    let tracks = table.full.clone();
    let subtitle =
        (followers > 0).then(|| i18n::count(followers as usize, "1 follower", "{count} followers"));

    let selected = selected(app, &groups);
    let selected = if selected != "tracks"
        && app.discography_ready(&id, &selected, cx)
        && count_of(&albums, &selected) == 0
    {
        "tracks".to_owned()
    } else {
        selected
    };

    let summary = Follow::spotify(
        FollowKind::Artist,
        &artist_id,
        &artist_name,
        artist_image.clone(),
    );
    let menu_summary = summary.clone();
    let songs = if selected == "tracks" {
        tracks.as_slice()
    } else {
        &[]
    };
    let header = page::show(
        app,
        cx,
        Header {
            cover: artist_image.as_deref(),
            covers: &[],
            radius: 6.0,
            title: &artist_name,
            subtitle,
            link: None,
            save: None,
            follow: Some(summary),
            play: Some(Play::list(
                app,
                cx,
                songs,
                selected == "tracks" && !tracks.is_empty(),
                Box::new(cx.listener({
                    let tracks = tracks.clone();
                    move |this, _: &gpui::ClickEvent, _, cx| {
                        if !tracks.is_empty() {
                            this.toggle_list(&tracks, cx);
                            cx.notify();
                        }
                    }
                })),
            )),
            extra: None,
            actions: (selected == "tracks" && !tracks.is_empty()).then(|| {
                let tracks = tracks.clone();
                let id = artist_id.clone();
                let summary = menu_summary.clone();
                Box::new(move |this: &App, cx: &gpui::App| {
                    let followed = this.following().iter().any(|item| item.id == summary.id);
                    let lead = vec![actions::follow(&summary, followed)];
                    actions::page(this, cx, (*tracks).clone(), "artist", &id, lead)
                }) as Box<dyn Fn(&App, &gpui::App) -> Vec<Item>>
            }),
        },
    );

    let albums = Rc::new(albums);
    let tabs = tabs(app, cx, window, &id, albums.as_slice(), &groups, &selected);
    let content = content(app, cx, window, &id, albums, &selected);
    div()
        .size_full()
        .flex()
        .flex_col()
        .gap(px(16.0))
        .child(header)
        .child(tabs)
        .child(content)
        .into_any_element()
}

fn content(
    app: &mut App,
    cx: &mut Context<App>,
    window: &Window,
    id: &str,
    albums: Rc<Vec<Album>>,
    selected: &str,
) -> AnyElement {
    if selected == "tracks" {
        let table = app.artist_rows(id, cx);
        return page::panel(list::show(
            app,
            cx,
            list::List {
                key: format!("artist:{id}"),
                id: "artist-tracks",
                table,
                playlist: None,
                removable: false,
                shape: row::Shape::Song,
                focus: true,
            },
        ));
    }

    if !app.discography_ready(id, selected, cx) {
        return page::panel(loading::spinner());
    }

    let filtered: Rc<Vec<usize>> = Rc::new(
        albums
            .iter()
            .enumerate()
            .filter(|(_, album)| group_of(album).eq_ignore_ascii_case(selected))
            .map(|(index, _)| index)
            .collect(),
    );
    let cell = grid::cell(window);
    let grid = app.ui.artist_grid;
    let scroll = app.scroll(format!("artist-albums:{id}"));
    let rows = page::grid(
        cx,
        window,
        "artist-albums",
        &scroll,
        grid,
        cell,
        filtered.len(),
        move |this, cx, position| {
            let album = albums.get(*filtered.get(position)?)?;
            Some(if grid {
                tile(this, cx, album, cell, true)
            } else {
                list_row(this, cx, album, true)
            })
        },
    );

    let body = div()
        .relative()
        .flex_1()
        .h_full()
        .min_h(px(0.0))
        .child(rows)
        .child(scroll::bar("artist-albums", &scroll))
        .into_any_element();

    let toggle = div()
        .flex()
        .justify_end()
        .px(px(6.0))
        .pt(px(6.0))
        .child(grid::toggle(
            "artist-view",
            grid,
            32.0,
            cx.listener(|this, _: &gpui::ClickEvent, _, cx| {
                this.ui.artist_grid = true;
                cx.notify();
            }),
            cx.listener(|this, _: &gpui::ClickEvent, _, cx| {
                this.ui.artist_grid = false;
                cx.notify();
            }),
        ));
    page::panel(
        div()
            .size_full()
            .flex()
            .flex_col()
            .child(toggle)
            .child(body),
    )
}
