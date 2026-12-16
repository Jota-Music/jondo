use std::rc::Rc;

use gpui::{
    AnyElement, Context, InteractiveElement, IntoElement, ParentElement, ScrollStrategy,
    StatefulInteractiveElement, Styled, Window, div, px, uniform_list,
};

use crate::library::views::track::jump;
use crate::shared::i18n::{self, t};
use crate::shared::ui::views::components::{scroll, text};
use crate::shared::ui::views::design::icons;
use crate::shared::ui::views::design::theme;
use crate::shared::ui::views::reorder;
use crate::shell::Reorder;
use crate::shell::views::App;
use crate::shell::views::sheet;

use super::row::*;

/// The title row plus the divider under it: the sheet's max height has to be
/// split between the header and the list.
const HEADER: f32 = 45.0;
/// A queue with one or two songs would otherwise shrink the panel to a sliver.
const FLOOR: f32 = 208.0;

pub fn queue(app: &mut App, window: &mut Window, cx: &mut Context<App>) -> AnyElement {
    if let Some(at) = app.ui.queue_closing
        && at.elapsed() >= sheet::DURATION
    {
        app.ui.queue_closing = None;
        cx.notify();
    }

    if !app.ui.queue_open && app.ui.queue_closing.is_none() {
        return div().into_any_element();
    }

    let closing = app.ui.queue_closing;
    let has_song = app.player.read(cx).current().is_some();
    let count = app.player.read(cx).queue.songs.len();
    let current = app.player.read(cx).queue.at;
    let position = (count > 0).then(|| current.min(count - 1) + 1);
    let entity = cx.entity();
    let scroll = app.scroll("queue");
    let top = scroll.clone();
    // A scroll asked for by the handle is already queued for this layout, so
    // the pill stays hidden while it lands and cannot outlive the jump.
    let jumping = scroll.0.borrow().deferred_scroll_to_item.is_some();
    let away = if !jumping && position.is_some() {
        jump::offscreen(&scroll, current, count, 4.0)
    } else {
        None
    };

    let narrow = window.viewport_size().width < px(640.0);
    let revision = app.player.read(cx).queue.revision;
    let visible = match &app.models.queue_visible {
        Some((cached, ids)) if *cached == revision => ids.clone(),
        _ => {
            let (revision, ids) = {
                let player = app.player.read(cx);
                (
                    player.queue.revision,
                    Rc::new(
                        player
                            .queue
                            .songs
                            .iter()
                            .map(|song| song.id.clone())
                            .collect::<Vec<_>>(),
                    ),
                )
            };
            app.models.queue_visible = Some((revision, ids.clone()));
            ids
        }
    };
    let touch = cx.processor(|this: &mut App, event: gpui::LongPressEvent, _, cx| {
        let claimed = this.touch(&Reorder::Queue, &event, cx);
        if claimed {
            cx.notify();
        }

        claimed
    });
    let rows = uniform_list("queue-scroll", count, move |range, _window, cx| {
        range
            .filter_map(|index| {
                entity.update(cx, |this, cx| {
                    let song = this.player.read(cx).queue.songs.get(index)?.clone();
                    Some(
                        queue_row(this, cx, index, &song, current == index, narrow, &visible)
                            .into_any_element(),
                    )
                })
            })
            .collect::<Vec<_>>()
    })
    .track_scroll(&scroll)
    .h_full();

    let body = if count == 0 {
        div()
            .pl(px(8.0))
            .pr(px(16.0))
            .pb(px(12.0))
            .pt(px(4.0))
            .child(
                div()
                    .flex()
                    .flex_col()
                    .items_center()
                    .justify_center()
                    .gap(px(8.0))
                    .min_h(px(160.0))
                    .px(px(16.0))
                    .py(px(40.0))
                    .text_center()
                    .child(text::text(t("Empty queue."), 14.0, theme::MUTED))
                    .child(text::text(
                        t("Pick a playlist and click a track to start."),
                        12.0,
                        theme::ZINC_600,
                    )),
            )
            .into_any_element()
    } else {
        let limit = (sheet::space(window, narrow, has_song) - px(HEADER).as_f32()).max(0.0);
        let pill = away.and_then(|above| {
            let song = app.player.read(cx).queue.songs.get(current)?.clone();
            Some(
                jump::pill(app, "queue-jump", &song, above)
                    .debug_selector(|| "queue-jump".to_owned())
                    .on_click(cx.listener(move |this, _: &gpui::ClickEvent, _, cx| {
                        cx.stop_propagation();
                        this.scroll("queue")
                            .scroll_to_item(current.saturating_sub(1), ScrollStrategy::Top);
                        cx.notify();
                    }))
                    .into_any_element(),
            )
        });
        let gap = if pill.is_some() && jump::ending(&scroll) {
            jump::GAP
        } else {
            12.0
        };

        div()
            .relative()
            .h(gpui::px(
                (count as f32 * px(ROW).as_f32())
                    .max(px(FLOOR).as_f32())
                    .min(limit),
            ))
            .min_h(px(0.0))
            .id("queue-rows")
            .debug_selector(|| "queue-body".to_owned())
            .on_click(cx.listener(|this, _: &gpui::ClickEvent, _, cx| {
                if !this.selection.is_empty() {
                    this.clear_selection();
                    cx.notify();
                }
            }))
            .child(reorder::Touch::new(touch))
            .child(rows.pl(px(8.0)).pr(px(16.0)).pb(px(gap)).pt(px(4.0)))
            .child(scroll::bar("queue", &scroll))
            .children(pill)
            .into_any_element()
    };

    let content = div()
        .relative()
        .debug_selector(|| "queue-sheet".to_owned())
        .flex()
        .flex_col()
        .flex_1()
        .min_h(px(0.0))
        // The sheet panel occludes the window, so a mouse up inside it never
        // reaches the root that settles drags elsewhere: the queue settles its
        // own drop here.
        .on_mouse_up(
            gpui::MouseButton::Left,
            cx.listener(|this, _: &gpui::MouseUpEvent, _, cx| {
                if this.ui.drag_queue_from.is_some() {
                    this.finish_drag(cx);
                    cx.notify();
                }
            }),
        )
        .on_mouse_up_out(
            gpui::MouseButton::Left,
            cx.listener(|this, _: &gpui::MouseUpEvent, _, cx| {
                if this.ui.drag_queue_from.is_some() {
                    this.finish_drag(cx);
                    cx.notify();
                }
            }),
        )
        .child(sheet::header(sheet::Header {
            title: None,
            subtitle: None,
            icon: Some((icons::LIST_MUSIC, app.accent)),
            size: 16.0,
            detail: Some(
                text::numeric(
                    match position {
                        Some(position) => format!("{position} / {count}"),
                        None => i18n::count(count, "1 song", "{count} songs"),
                    },
                    12.0,
                    theme::MUTED,
                )
                .into_any_element(),
            ),
        }))
        .child(div().w_full().h(px(1.0)).bg(theme::BORDER))
        .child(body);

    let bar = has_song;
    sheet::Sheet::new(
        "queue",
        closing,
        |this, _, cx| {
            this.close_queue();
            cx.notify();
        },
        content,
    )
    .bar(bar)
    .at_top(move || top.0.borrow().base_handle.offset().y >= gpui::px(0.0))
    .show(window, cx)
}
