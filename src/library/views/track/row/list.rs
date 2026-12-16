use std::ops::Range;
use std::rc::Rc;

use gpui::prelude::FluentBuilder as _;
use gpui::{
    AnyElement, Context, CursorStyle, Entity, InteractiveElement, IntoElement, ParentElement,
    StatefulInteractiveElement, Styled, Window, div, px,
};

use crate::catalog::domain::Song;
use crate::catalog::views::cover;
use crate::shared::ui::views::components::paint::Scope;
use crate::shared::ui::views::components::{hold, hover, text};
use crate::shared::ui::views::design::theme;
use crate::shared::ui::views::reorder;
use crate::shell::Reorder;
use crate::shell::views::App;
use crate::shell::views::menu::Menu;

use super::super::actions;

#[allow(clippy::too_many_arguments)]
pub fn items(
    entity: Entity<App>,
    songs: Rc<Vec<Song>>,
    visible: Rc<Vec<String>>,
    rows: Option<Rc<Vec<usize>>>,
    playlist: Option<String>,
    removable: bool,
    reorder: bool,
    shape: Shape,
) -> impl Fn(Range<usize>, &mut Window, &mut gpui::App) -> Vec<AnyElement> + 'static {
    move |range, _window, cx| {
        range
            .filter_map(|slot| {
                let index = match &rows {
                    Some(rows) => *rows.get(slot)?,
                    None => slot,
                };

                let song = songs.get(slot)?;
                Some(entity.update(cx, |this, cx| {
                    list(
                        this,
                        cx,
                        song,
                        slot,
                        index,
                        &songs,
                        &visible,
                        playlist.as_deref(),
                        removable,
                        reorder,
                        shape,
                    )
                    .into_any_element()
                }))
            })
            .collect()
    }
}

#[allow(clippy::too_many_arguments)]
pub fn list(
    app: &mut App,
    cx: &mut Context<App>,
    song: &Song,
    slot: usize,
    index: usize,
    songs: &Rc<Vec<Song>>,
    visible: &Rc<Vec<String>>,
    playlist: Option<&str>,
    removable: bool,
    reorder: bool,
    shape: Shape,
) -> impl IntoElement {
    let art = cover::art(
        &mut app.covers,
        song.cover.as_deref().unwrap_or_default(),
        40.0,
        40.0,
        6.0,
    );
    let current = app
        .player
        .read(cx)
        .current()
        .is_some_and(|playing| playing.id == song.id);
    let playing = app.player.read(cx).playing;
    let loading = app.player.read(cx).busy();
    let accent = app.accent;
    let selected = app.selection.iter().any(|id| id == &song.id);
    let broken = song.broken;
    let row_id = gpui::ElementId::Name(
        format!("song-row-{}-{index}", playlist.unwrap_or("collection")).into(),
    );
    let fade = hover::value(&row_id, std::time::Instant::now());
    let dragging = app.ui.reorder.is_some();
    let lit = if dragging {
        0.0
    } else if selected {
        1.0
    } else if broken {
        0.0
    } else {
        fade
    };

    let id = song.id.clone();
    let visible = visible.clone();
    let credits_scope = format!("row-{}-{index}", playlist.unwrap_or("collection"));
    let playlist = playlist.map(str::to_owned);
    let click_songs = songs.clone();
    let trigger_songs = songs.clone();
    let menu_songs = songs.clone();
    let lifted = reorder && app.ui.drag_from == Some(index);
    let dropping =
        reorder && app.ui.drag_from.is_some() && !lifted && app.ui.drag_to == Some(index);

    let press = cx.listener(move |this: &mut App, event: &gpui::MouseDownEvent, _, cx| {
        if reorder && this.selection.is_empty() {
            this.ui.pressed_song = Some((index, event.position));
        }

        cx.stop_propagation();
    });
    let over = cx.listener({
        let playlist = playlist.clone();
        let row = row_id.clone();
        move |this: &mut App, event: &gpui::MouseMoveEvent, _, cx| {
            if !reorder || event.pressed_button != Some(gpui::MouseButton::Left) {
                return;
            }

            let Some((from, start)) = this.ui.pressed_song else {
                return;
            };

            let Some(playlist) = playlist.as_ref() else {
                return;
            };

            if this.ui.drag_from.is_none() {
                if (event.position - start).magnitude() < reorder::DRAG {
                    return;
                }

                hover::set_in(Scope::Page, &row, false, std::time::Instant::now(), false);
                this.ui.reorder = Some(Reorder::Playlist(playlist.clone()));
                this.ui.drag_playlist = Some(playlist.clone());
            }

            this.ui.drag_pointer = Some(event.position);
            let changed = this.ui.drag_from != Some(from) || this.ui.drag_to != Some(index);
            this.ui.drag_from = Some(from);
            this.ui.drag_to = Some(index);
            let scrolling = this.scrolling(cx);
            let edge = scrolling != this.ui.drag_scroll;
            this.ui.drag_scroll = scrolling;
            if changed || edge {
                cx.notify();
            }
        }
    });

    let trigger_id = format!(
        "song-actions-{}-{index}",
        playlist.as_deref().unwrap_or("collection")
    );
    // A long press reorders when this list is reorderable; everywhere else it
    // is the phone's right click and opens the same actions menu.
    let hold = (!reorder).then(|| {
        let entity = cx.entity();
        let songs = songs.clone();
        let playlist = playlist.clone();
        hold::hold(move |position, _, cx| {
            entity.update(cx, |this, cx| {
                let (header, items) =
                    commands(this, cx, &songs, slot, removable, playlist.as_deref());
                if items.is_empty() {
                    return;
                }

                this.menu = Some(Menu::context(position, header, items, 0.0));
                this.notify_shell(cx);
            });
        })
    });
    let trigger = actions::trigger(
        cx,
        trigger_id,
        {
            let playlist = playlist.clone();
            move |this, cx| {
                commands(
                    this,
                    cx,
                    &trigger_songs,
                    slot,
                    removable,
                    playlist.as_deref(),
                )
            }
        },
        0.0,
    );

    div()
        .id(row_id.clone())
        .debug_selector(move || format!("song-row-{index}"))
        .relative()
        .w_full()
        .h(px(shape.height()))
        .flex()
        .items_center()
        .justify_between()
        .gap(px(if shape == Shape::Video { 12.0 } else { 8.0 }))
        // Jota's row is `pl-4 pr-2` on the phone; the panel keeps the right
        // gutter, so the row's own 8 lands 24 from the edge next to the play.
        .when(crate::shared::ui::views::components::narrow(), |row| {
            row.pl(px(16.0)).pr(px(8.0))
        })
        .when(!crate::shared::ui::views::components::narrow(), |row| {
            row.px(px(12.0))
        })
        .border_b_1()
        .border_color(theme::ZINC_900)
        .when(!broken, |this| {
            this.cursor(if app.ui.drag_from.is_some() {
                CursorStyle::ClosedHand
            } else {
                CursorStyle::PointingHand
            })
        })
        .bg(theme::alpha(theme::ZINC_800, 0.6 * lit))
        .when(dropping, |this| this.bg(theme::alpha(accent, 0.15)))
        .when(lifted, |this| this.opacity(0.4))
        .when(!broken, |this| {
            this.on_hover(cx.listener({
                let id = row_id.clone();
                move |this, on: &bool, window, cx| {
                    // A lifted row paints its own state; a hover fade under the
                    // pointer would only keep rebuilding the page every frame.
                    if this.ui.reorder.is_some() {
                        return;
                    }

                    hover::track(Scope::Page, &id, *on, window, cx);
                }
            }))
        })
        .on_mouse_down(gpui::MouseButton::Left, press)
        .when(reorder, |this| this.on_mouse_move(over))
        .on_mouse_down(
            gpui::MouseButton::Right,
            cx.listener(move |this, event: &gpui::MouseDownEvent, _, cx| {
                let (header, items) =
                    commands(this, cx, &menu_songs, slot, removable, playlist.as_deref());
                if items.is_empty() {
                    return;
                }

                this.menu = Some(Menu::context(event.position, header, items, 0.0));
                this.notify_shell(cx);
            }),
        )
        .on_click(cx.listener(move |this, event: &gpui::ClickEvent, _, cx| {
            if this.ui.drag_from.is_some() {
                // The click stops the mouse up here, so the page never sees
                // it: settle the drag before swallowing the click.
                this.finish_drag(cx);
                cx.stop_propagation();
                cx.notify();
                return;
            }

            if broken {
                return;
            }

            cx.stop_propagation();
            let touch = cfg!(target_os = "android") || matches!(event, gpui::ClickEvent::Touch(_));
            if touch {
                if this.selection.is_empty() {
                    this.play_list(click_songs.as_ref().clone(), slot, cx);
                } else {
                    this.select_toggle(&id, slot);
                }

                cx.notify();
                return;
            }

            let double =
                matches!(event, gpui::ClickEvent::Mouse(mouse) if mouse.down.click_count >= 2);
            let modifiers = event.modifiers();
            if double {
                this.select_single(&id, slot);
                this.play_list(click_songs.as_ref().clone(), slot, cx);
            } else if modifiers.shift
                && !this.selection.is_empty()
                && let Some(anchor) = this.anchor
            {
                this.select_range(&visible, anchor, slot);
            } else if modifiers.platform || modifiers.control {
                this.select_toggle(&id, slot);
            } else {
                this.select_single(&id, slot);
            }

            if let Some(song) = click_songs.get(slot) {
                this.identify(song);
            }

            cx.notify();
        }))
        .when_some(hold, |this, hold| this.child(hold))
        .child(cell(
            app,
            cx,
            song,
            art,
            current,
            loading,
            playing,
            accent,
            broken,
            credits_scope,
        ))
        .child(
            div()
                .flex_none()
                .flex()
                .items_center()
                .gap(px(8.0))
                .when(!broken, |this| {
                    this.child(div().flex().items_center().child(trigger))
                })
                .when(shape == Shape::Song, |this| {
                    this.child(text::numeric(
                        crate::shared::kernel::app::format::time(song.duration as f64),
                        12.0,
                        theme::FAINT,
                    ))
                }),
        )
        .when(reorder, |this| {
            this.child(
                div()
                    .absolute()
                    .inset_0()
                    .border_1()
                    .when(dropping, |ring| {
                        ring.border_color(theme::alpha(accent, 0.5))
                    })
                    .when(!dropping, |ring| {
                        ring.border_color(theme::alpha(accent, 0.0))
                    }),
            )
        })
}

use super::view::{cell, commands};

#[derive(Clone, Copy, PartialEq, Eq)]
pub enum Shape {
    Song,
    Video,
}

impl Shape {
    pub fn height(self) -> f32 {
        match self {
            Self::Song => reorder::ROW,
            Self::Video => 56.0,
        }
    }
}
