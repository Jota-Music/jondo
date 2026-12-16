use gpui::prelude::FluentBuilder as _;
use gpui::{
    AnyElement, Context, InteractiveElement, IntoElement, ParentElement, ScrollStrategy,
    StatefulInteractiveElement, Styled, div, px, uniform_list,
};

use crate::library::views::track::jump;
use crate::library::views::track::row::{self, Shape};
use crate::shared::ui::views::components::scroll;
use crate::shared::ui::views::reorder;
use crate::shell::views::App;
use crate::shell::{Order, Reorder, Table};

/// A song list page: the uniform list over a shared table, the scroll handle
/// and the scrollbar. The caller only wraps it in a panel.
pub struct List {
    pub key: String,
    pub id: &'static str,
    pub table: Table,
    pub playlist: Option<String>,
    pub removable: bool,
    pub shape: Shape,
    /// Whether the list opens on the playing row and offers the pill that
    /// returns to it once it scrolls out of view.
    pub focus: bool,
}

impl List {
    /// A tracklist a page owns: no playlist to reorder or remove from, each row
    /// painted as a song, and the playing row centered when it opens.
    pub fn songs(key: String, id: &'static str, table: Table) -> Self {
        Self {
            key,
            id,
            table,
            playlist: None,
            removable: false,
            shape: Shape::Song,
            focus: true,
        }
    }
}

pub fn show(app: &mut App, cx: &mut Context<App>, list: List) -> AnyElement {
    let entity = cx.entity();
    let key = list.key.clone();
    let scroll = app.scroll(key.clone());
    let count = list.table.rows.len();
    let reorder = list.playlist.is_some()
        && list.removable
        && app.pages.playlist.query.trim().is_empty()
        && app.pages.playlist.order == Order::Added
        && crate::catalog::domain::reorderable(true, &list.table.full, &list.table.ids);
    let now = app.player.read(cx).current().cloned();
    let position = now
        .as_ref()
        .and_then(|song| list.table.ids.iter().position(|id| id == &song.id));
    let first = list.focus && count > 0 && app.ui.opened.insert(key.clone());
    if let Some(index) = first.then_some(position).flatten() {
        scroll.scroll_to_item(index, ScrollStrategy::Center);
    }

    // A scroll already queued by the handle lands on this layout, so the pill
    // is hidden for that frame instead of pointing at the old position.
    let jumping = scroll.0.borrow().deferred_scroll_to_item.is_some();
    let jump = if !jumping {
        position.and_then(|index| {
            jump::offscreen(&scroll, index, count, 0.0).map(|above| (index, above))
        })
    } else {
        None
    };

    let pill = jump.and_then(|(index, above)| {
        let song = now.as_ref()?;
        let key = key.clone();
        Some(
            jump::pill(
                app,
                gpui::ElementId::Name(format!("{}-jump", list.id).into()),
                song,
                above,
            )
            .on_click(cx.listener(move |this, _: &gpui::ClickEvent, _, cx| {
                cx.stop_propagation();
                this.scroll(key.clone())
                    .scroll_to_item(index, ScrollStrategy::Center);
                cx.notify();
            }))
            .into_any_element(),
        )
    });
    let gap = if pill.is_some() && jump::ending(&scroll) {
        jump::GAP
    } else {
        0.0
    };

    let rows = uniform_list(
        list.id,
        count,
        row::items(
            entity,
            list.table.songs.clone(),
            list.table.ids.clone(),
            Some(list.table.rows.clone()),
            list.playlist.clone(),
            list.removable,
            reorder,
            list.shape,
        ),
    )
    .track_scroll(&scroll);
    let touch = list.playlist.as_ref().filter(|_| reorder).map(|id| {
        let id = id.clone();
        let handler = cx.processor(move |this: &mut App, event: gpui::LongPressEvent, _, cx| {
            let claimed = this.touch(&Reorder::Playlist(id.clone()), &event, cx);
            if claimed {
                cx.notify();
            }

            claimed
        });
        reorder::Touch::new(handler)
    });
    div()
        .id(gpui::ElementId::Name(format!("{}-list", list.id).into()))
        .relative()
        .size_full()
        .on_click(cx.listener(|this, _: &gpui::ClickEvent, _, cx| {
            if !this.selection.is_empty() {
                this.clear_selection();
                cx.notify();
            }
        }))
        .when_some(touch, |this, touch| this.child(touch))
        .child(
            rows.pr(px(if crate::shared::ui::views::components::narrow() {
                16.0
            } else {
                15.0
            }))
            .pb(px(gap))
            .h_full(),
        )
        .child(scroll::bar("track-list", &scroll))
        .children(pill)
        .into_any_element()
}
