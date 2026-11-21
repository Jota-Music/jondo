use gpui::{
    Context, Div, ElementId, InteractiveElement, ParentElement, SharedString, Stateful,
    StatefulInteractiveElement, Styled, div, px,
};

use crate::shared::ui::views::components::tip::tip;

use crate::app::Route;
use crate::app::views::App;
use crate::app::views::menu::{Command, Item, Menu, toggle};
use crate::music::domain::{Follow, Playlist, Song, Source};
use crate::shared::i18n::t;
use crate::shared::ui::views::components::hover;
use crate::shared::ui::views::components::paint::Scope;
use crate::shared::ui::views::design::icons;
use crate::shared::ui::views::design::theme;

use super::links::{page_link, radio_id, spotify_link, youtube_link};

/// The context menu of the track the player is on, which the bar, the compact
/// player and the full panel all open the same way.
pub fn current(app: &App, cx: &gpui::App, tail: Vec<Item>) -> Vec<Item> {
    app.player
        .read(cx)
        .current()
        .cloned()
        .map(|song| {
            track(
                app,
                cx,
                Vec::new(),
                vec![song],
                Command::Toggle,
                None,
                None,
                None,
                tail,
            )
        })
        .unwrap_or_default()
}

#[allow(clippy::too_many_arguments)]
pub fn track(
    app: &App,
    cx: &gpui::App,
    mut lead: Vec<Item>,
    targets: Vec<Song>,
    play: Command,
    toggle: Option<(String, usize)>,
    select_all: Option<Vec<Song>>,
    remove: Option<Command>,
    tail: Vec<Item>,
) -> Vec<Item> {
    let list: Vec<Song> = targets.into_iter().filter(|song| !song.broken).collect();
    if list.is_empty() {
        lead.extend(tail);
        return lead;
    }

    let single = list.len() == 1;
    let playing = single
        && app.player.read(cx).playing
        && app
            .player
            .read(cx)
            .current()
            .is_some_and(|current| current.id == list[0].id);

    let mut items = lead;
    items.push(Item::new(
        if playing {
            icons::PAUSE_LINE
        } else {
            icons::PLAY_LINE
        },
        if playing { t("Pause") } else { t("Play") },
        if playing { Command::Toggle } else { play },
    ));
    items.push(Item::new(
        icons::LIST_PLUS,
        t("Add to queue"),
        Command::Enqueue(list.clone()),
    ));
    items.push(Item::new(
        icons::SQUARE_PLUS,
        t("Add to playlist"),
        Command::Pick(list.clone()),
    ));

    if (select_all.is_some() || list.len() > 1) && list.len() > 1 {
        let all = list
            .iter()
            .all(|song| app.selection.iter().any(|id| id == &song.id));
        items.push(Item::new(
            if all {
                icons::SQUARE
            } else {
                icons::LIST_CHECKS
            },
            if all {
                t("Deselect all")
            } else {
                t("Select all")
            },
            if all {
                Command::Clear
            } else {
                Command::Select(list.clone())
            },
        ));
    }

    if let Some((id, index)) = toggle.filter(|_| single) {
        let selected = app.selection.iter().any(|item| item == &id);
        items.push(Item::new(
            if selected {
                icons::SQUARE
            } else {
                icons::SQUARE_CHECK
            },
            if selected { t("Deselect") } else { t("Select") },
            Command::ToggleOne(id, index),
        ));
    }

    if single {
        if list[0].source == Source::Spotify {
            items.push(Item::new(
                icons::RADIO,
                t("Go to radio"),
                Command::Open(Route::Playlist(radio_id(&list[0].id))),
            ));
        }

        items.push(Item::new(
            icons::LINK_2,
            t("Assign audio"),
            Command::Edit(list[0].clone()),
        ));
    }

    if let Some(remove) = remove {
        items.push(Item::danger(
            icons::TRASH_2,
            t("Remove from playlist"),
            remove,
        ));
    }

    if single {
        if let Some(link) = spotify_link(&list[0]) {
            items.push(Item::new(
                icons::Icon::Spotify,
                t("Share Spotify"),
                Command::Copy(link),
            ));
        }

        if let Some(link) = youtube_link(&list[0]) {
            items.push(Item::new(
                icons::Icon::YouTube,
                t("Share YouTube"),
                Command::Copy(link),
            ));
        }
    }

    items.extend(tail);
    items.sort_by_key(|item| item.danger);
    items
}

pub fn page(
    app: &App,
    cx: &gpui::App,
    songs: Vec<Song>,
    page: &str,
    id: &str,
    lead: Vec<Item>,
) -> Vec<Item> {
    let playable: Vec<Song> = songs.iter().filter(|song| !song.broken).cloned().collect();
    if playable.is_empty() {
        return lead;
    }

    let tail = page_link(page, id)
        .map(|link| vec![Item::new(icons::LINK_2, t("Share"), Command::Copy(link))])
        .unwrap_or_default();
    track(
        app,
        cx,
        lead,
        playable.clone(),
        Command::Play(playable.clone(), 0),
        None,
        Some(playable),
        None,
        tail,
    )
}

/// The follow toggle an artist, a channel or a user carries in its menu.
pub fn follow(summary: &Follow, followed: bool) -> Item {
    Item::new(
        if followed {
            icons::HEART_FILL
        } else {
            icons::HEART
        },
        if followed { t("Unfollow") } else { t("Follow") },
        Command::Follow(summary.clone()),
    )
    .on(followed)
}

pub fn channel(app: &App, summary: &Follow, id: &str) -> Vec<Item> {
    let followed = app.following().iter().any(|item| item.id == summary.id);
    let mut items = vec![follow(summary, followed)];
    if let Some(link) = page_link("channel", id) {
        items.push(Item::new(icons::LINK_2, t("Share"), Command::Copy(link)));
    }

    items.sort_by_key(|item| item.danger);
    items
}

pub fn playlist(app: &App, playlist: &Playlist, cx: &gpui::App) -> Vec<Item> {
    let tracks: Vec<Song> = app
        .songs(&playlist.id, cx)
        .iter()
        .filter(|song| !song.broken)
        .cloned()
        .collect();
    let mut items = Vec::new();

    if !playlist.is_local() && !playlist.liked() && !playlist.radio() {
        let saved = app.is_saved(&playlist.id);
        items.push(
            Item::new(
                if saved {
                    icons::HEART_FILL
                } else {
                    icons::HEART
                },
                if saved {
                    t("Unfollow playlist")
                } else {
                    t("Follow playlist")
                },
                Command::PlaylistSave(playlist.clone()),
            )
            .on(saved),
        );
    }

    if let Some(link) = page_link("playlist", &playlist.id) {
        items.push(Item::new(icons::LINK_2, t("Share"), Command::Copy(link)));
    }

    if !tracks.is_empty() {
        let all = tracks
            .iter()
            .all(|song| app.selection.iter().any(|id| id == &song.id));
        items.push(Item::new(
            icons::LIST_PLUS,
            t("Add to queue"),
            Command::Enqueue(tracks.clone()),
        ));
        items.push(Item::new(
            icons::SQUARE_PLUS,
            t("Add to playlist"),
            Command::Pick(tracks.clone()),
        ));
        items.push(Item::new(
            if all {
                icons::SQUARE
            } else {
                icons::LIST_CHECKS
            },
            if all {
                t("Deselect all")
            } else {
                t("Select all")
            },
            if all {
                Command::Clear
            } else {
                Command::Select(tracks)
            },
        ));
    }

    if playlist.is_local() {
        items.push(Item::new(
            icons::PENCIL,
            t("Rename playlist"),
            Command::PlaylistRename(playlist.id.clone(), playlist.name.clone()),
        ));
        items.push(Item::danger(
            icons::TRASH_2,
            t("Delete playlist"),
            Command::PlaylistDelete(playlist.id.clone()),
        ));
    }

    items.sort_by_key(|item| item.danger);
    items
}

pub fn album_card(app: &App, album: &crate::music::domain::Album, cx: &gpui::App) -> Vec<Item> {
    let playing = app.album(&album.id, cx).is_some_and(|loaded| {
        app.player.read(cx).playing
            && app
                .player
                .read(cx)
                .current()
                .is_some_and(|song| loaded.tracks.iter().any(|item| item.id == song.id))
    });
    let mut items = vec![Item::new(
        if playing {
            icons::PAUSE_LINE
        } else {
            icons::PLAY_LINE
        },
        if playing { t("Pause") } else { t("Play") },
        if playing {
            Command::Toggle
        } else {
            Command::AlbumPlay(album.id.clone())
        },
    )];
    if let Some(link) = page_link("album", &album.id) {
        items.push(Item::new(icons::LINK_2, t("Share"), Command::Copy(link)));
    }

    items.sort_by_key(|item| item.danger);
    items
}

pub fn shelf(app: &App, playlist: &Playlist, cx: &gpui::App) -> Vec<Item> {
    let mut items = Vec::new();
    let playing = app.player.read(cx).playing
        && app.player.read(cx).current().is_some_and(|song| {
            app.songs(&playlist.id, cx)
                .iter()
                .any(|item| item.id == song.id)
        });
    items.push(Item::new(
        if playing {
            icons::PAUSE_LINE
        } else {
            icons::PLAY_LINE
        },
        if playing { t("Pause") } else { t("Play") },
        Command::PlaylistPlay(playlist.id.clone()),
    ));

    if !playlist.is_local() && !playlist.liked() && !playlist.radio() {
        let saved = app.is_saved(&playlist.id);
        items.push(
            Item::new(
                if saved {
                    icons::HEART_FILL
                } else {
                    icons::HEART
                },
                if saved {
                    t("Unfollow playlist")
                } else {
                    t("Follow playlist")
                },
                Command::PlaylistSave(playlist.clone()),
            )
            .on(saved),
        );
    }

    if let Some(link) = page_link("playlist", &playlist.id) {
        items.push(Item::new(icons::LINK_2, t("Share"), Command::Copy(link)));
    }

    if playlist.is_local() {
        items.push(Item::danger(
            icons::TRASH_2,
            t("Remove"),
            Command::PlaylistDelete(playlist.id.clone()),
        ));
    }

    items.sort_by_key(|item| item.danger);
    items
}

pub fn queue(app: &App, cx: &gpui::App, index: usize) -> Vec<Item> {
    let songs = &app.player.read(cx).queue.songs;
    let Some(song) = songs.get(index) else {
        return Vec::new();
    };

    let mut items = Vec::new();
    if index + 1 < songs.len() {
        items.push(Item::new(
            icons::CHEVRON_DOWN,
            t("Move down"),
            Command::QueueDown(index),
        ));
    }

    if index != app.player.read(cx).queue.at && index != app.player.read(cx).queue.at + 1 {
        items.push(Item::new(
            icons::ARROW_UP_FROM_LINE,
            t("Below current"),
            Command::QueueSnap(index),
        ));
    }

    if let Some(link) = spotify_link(song) {
        items.push(Item::new(
            icons::Icon::Spotify,
            t("Share Spotify"),
            Command::Copy(link),
        ));
    }

    if let Some(link) = youtube_link(song) {
        items.push(Item::new(
            icons::Icon::YouTube,
            t("Share YouTube"),
            Command::Copy(link),
        ));
    }

    items.push(Item::danger(
        icons::TRASH_2,
        t("Remove"),
        Command::QueueRemove(index),
    ));
    items.sort_by_key(|item| item.danger);
    items
}

pub fn trigger<F>(
    cx: &mut Context<App>,
    id: impl Into<ElementId>,
    build: F,
    bottom: f32,
) -> Stateful<Div>
where
    F: Fn(&mut App, &gpui::App) -> (Option<SharedString>, Vec<Item>) + 'static,
{
    trigger_in(Scope::Both, cx, id, 28.0, build, bottom)
}

pub fn trigger_in<F>(
    scope: Scope,
    cx: &mut Context<App>,
    id: impl Into<ElementId>,
    size: f32,
    build: F,
    bottom: f32,
) -> Stateful<Div>
where
    F: Fn(&mut App, &gpui::App) -> (Option<SharedString>, Vec<Item>) + 'static,
{
    let id = id.into();
    let fade = hover::value(&id, std::time::Instant::now());
    div()
        .id(id.clone())
        .debug_selector({
            let id = id.clone();
            move || id.to_string()
        })
        .w(px(size))
        .h(px(size))
        .flex_none()
        .flex()
        .items_center()
        .justify_center()
        .rounded(px(6.0))
        .cursor_pointer()
        .on_hover({
            let id = id.clone();
            move |on: &bool, window, cx| {
                hover::track(scope, &id, *on, window, cx);
            }
        })
        .on_click(cx.listener(move |this, event: &gpui::ClickEvent, _, cx| {
            cx.stop_propagation();
            let (header, items) = build(this, cx);
            if items.is_empty() {
                return;
            }

            toggle(
                this,
                id.clone(),
                Menu::context(event.position(), header, items, bottom),
            );
            this.notify_shell(cx);
        }))
        .on_mouse_down(gpui::MouseButton::Left, |_, _, cx| cx.stop_propagation())
        .child(icons::icon(
            icons::ELLIPSIS_VERTICAL,
            16.0,
            theme::mix(theme::MUTED, theme::rgb(0xffffff), fade),
        ))
        .tooltip(tip(t("More actions")))
}

#[cfg(test)]
#[path = "actions.test.rs"]
mod tests;
