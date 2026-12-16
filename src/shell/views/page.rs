use gpui::prelude::FluentBuilder as _;
use gpui::{
    AnyElement, Context, Div, InteractiveElement, IntoElement, ParentElement,
    StatefulInteractiveElement, Styled, Window, div, px, uniform_list,
};

use crate::catalog::domain::Song;
use crate::catalog::views::cover;
use crate::library::domain::Playlist;
use crate::library::views::track::actions as track_actions;
use crate::shared::i18n::t;
use crate::shared::ui::views::components::{self, button, text};
use crate::shared::ui::views::design::icons;
use crate::shared::ui::views::design::theme;
use crate::shell::Route;
use crate::shell::views::App;
use crate::shell::views::menu::Item;

pub type Click = Box<dyn Fn(&gpui::ClickEvent, &mut Window, &mut gpui::App) + 'static>;
pub type Actions = Box<dyn Fn(&App, &gpui::App) -> Vec<Item>>;

pub struct Play {
    pub enabled: bool,
    pub playing: bool,
    /// Paused while the stream was still on its way. The button keeps the
    /// pause bars instead of switching to the play triangle mid-load.
    pub paused: bool,
    pub loading: bool,
    pub on_click: Click,
}

impl Play {
    /// The play button of a list page: it mirrors the player only while the
    /// player is on one of this page's own tracks, so another list's state
    /// never leaks into the header.
    pub fn list(app: &App, cx: &gpui::App, songs: &[Song], enabled: bool, on_click: Click) -> Play {
        let player = app.player.read(cx);
        let current = player.current().map(|song| song.id.as_str());
        let here = current.is_some_and(|id| songs.iter().any(|song| song.id == id));
        Play {
            enabled,
            playing: here && player.playing,
            paused: here && player.paused,
            loading: here && player.busy(),
            on_click,
        }
    }
}

pub struct Header<'a> {
    pub cover: Option<&'a str>,
    pub covers: &'a [String],
    pub radius: f32,
    pub title: &'a str,
    pub subtitle: Option<String>,
    pub link: Option<(String, Route)>,
    pub save: Option<Playlist>,
    pub follow: Option<crate::library::domain::Follow>,
    pub play: Option<Play>,
    pub extra: Option<AnyElement>,
    pub actions: Option<Actions>,
}

pub fn show(app: &mut App, cx: &mut Context<App>, header: Header<'_>) -> AnyElement {
    let art = cover::playlist(
        &mut app.covers,
        header.cover,
        header.covers,
        64.0,
        64.0,
        header.radius,
    );

    let play = header.play.map(|play| {
        let fill = if play.enabled {
            app.accent
        } else {
            theme::alpha(app.accent, 0.7)
        };

        let color = app.binary;
        if play.loading {
            button::circle_spinner(40.0, 20.0, fill, color).into_any_element()
        } else {
            button::circle(
                "page-play",
                if play.playing || play.paused {
                    icons::PAUSE
                } else {
                    icons::PLAY
                },
                40.0,
                20.0,
                fill,
                color,
                play.enabled,
                play.on_click,
            )
            .into_any_element()
        }
    });

    let mut actions = div().flex().items_center().gap(px(8.0));
    if let Some(extra) = header.extra {
        actions = actions.child(extra);
    }

    if let Some(save) = header.save {
        let on = app.is_saved(&save.id);
        actions = actions.child(button::heart(
            "page-save",
            on,
            app.accent,
            t("Save"),
            t("Unsave"),
            cx.listener(move |this, _: &gpui::ClickEvent, _, cx| {
                this.toggle_saved(&save, cx);
                cx.notify();
            }),
        ));
    }

    if let Some(follow) = header.follow {
        let on = app.following().iter().any(|artist| artist.id == follow.id);
        actions = actions.child(button::heart(
            "page-follow",
            on,
            app.accent,
            t("Follow"),
            t("Unfollow"),
            cx.listener(move |this, _: &gpui::ClickEvent, _, cx| {
                this.toggle_follow(&follow, cx);
                cx.notify();
            }),
        ));
    }

    if let Some(play) = play {
        actions = actions.child(play);
    }

    if let Some(build) = header.actions {
        actions = actions.child(track_actions::trigger(
            cx,
            "page-more",
            move |this, cx| (None, build(this, cx)),
            0.0,
        ));
    }

    // Every page holds the same three lines: title, count and link. A record
    // without one of them keeps an empty line, so the toolbar and the rows
    // below land at the same height on every page instead of shifting.
    let line = |text: String| {
        text::truncated(text, 14.0, theme::white(0.7), theme::Weight::Regular).into_any_element()
    };
    let count = line(header.subtitle.unwrap_or_else(|| "\u{00a0}".to_owned()));
    let link = match header.link {
        Some((label, route)) => div()
            .id(format!("page-link-{label}"))
            .cursor_pointer()
            .hover(|style| style.underline())
            .on_click(cx.listener(App::opening(route.clone())))
            .child(line(label))
            .into_any_element(),
        None => line("\u{00a0}".to_owned()),
    };
    head(art, |lines| {
        lines
            .child(text::truncated(
                header.title.to_owned(),
                20.0,
                theme::TEXT,
                theme::Weight::SemiBold,
            ))
            .child(count)
            .child(link)
    })
    .child(actions)
    .into_any_element()
}

/// The frame a page header paints: the artwork, its lines and room for the
/// actions the caller appends. A pending header passes the same frame with
/// shimmer lines, so the real one lands exactly where it was expected.
fn head(art: impl IntoElement, lines: impl FnOnce(Div) -> Div) -> Div {
    let narrow = components::narrow();
    div()
        .flex()
        .items_center()
        .gap(px(16.0))
        .when(narrow, |head| head.px(px(12.0)).pt(px(16.0)))
        .child(art)
        .child(lines(
            div()
                .flex_1()
                .min_w(px(120.0))
                .flex()
                .flex_col()
                .gap(px(4.0))
                .when(narrow, |lines| lines.h(px(64.0)).overflow_hidden()),
        ))
}

/// The header a page paints while its data is still on its way: the artwork
/// box and the name lines shimmer where the real header will land, so a page
/// never starts with a spinner and then swaps a whole header in. The caller
/// appends the actions it will keep once the data arrives.
pub fn pending(size: f32, radius: f32) -> Div {
    head(cover::shimmer(size, size, radius), |lines| {
        lines
            .overflow_hidden()
            .child(cover::shimmer(180.0, text::line(20.0), 4.0))
            .child(cover::shimmer(110.0, text::line(14.0), 4.0))
            .child(cover::shimmer(80.0, text::line(14.0), 4.0))
    })
}

/// The slot a pending header keeps for an action the real header will carry:
/// the heart, the source switch or the play button lands where it was already
/// waiting, so the row never shifts when the data arrives.
pub fn pending_action(child: impl IntoElement) -> Div {
    let side = if components::narrow() { 40.0 } else { 32.0 };
    div()
        .w(px(side))
        .h(px(side))
        .flex_none()
        .flex()
        .items_center()
        .justify_center()
        .rounded(px(6.0))
        .child(child)
}

pub fn panel(inner: impl IntoElement) -> AnyElement {
    crate::shared::ui::views::components::panel(inner).into_any_element()
}

/// The rows a card page paints: the uniform list walks `count` items in rows of
/// three, or one when the grid is off, and `build` turns an item index into the
/// card. The insets and the row height are the ones every card page keeps, so a
/// page cannot drift from the grid beside it.
#[allow(clippy::too_many_arguments)]
pub fn grid(
    cx: &mut Context<App>,
    window: &Window,
    id: &'static str,
    scroll: &gpui::UniformListScrollHandle,
    grid: bool,
    cell: f32,
    count: usize,
    build: impl Fn(&mut App, &mut Context<App>, usize) -> Option<AnyElement> + 'static,
) -> AnyElement {
    let height = if grid { cover::tile_height(cell) } else { 52.0 };
    let bottom = if components::grid::narrow(window) {
        16.0
    } else {
        12.0
    };
    grid_at(
        cx,
        window,
        id,
        scroll,
        grid,
        height,
        count,
        (components::grid::left(), components::grid::gutter(), bottom),
        build,
    )
}

/// The same rows for a card that names its own height: a shelf whose labels run
/// to another line keeps that line's box instead of borrowing the artwork's.
/// The insets are the caller's, because a padded shelf already carries the ones
/// its bar and its cards share.
#[allow(clippy::too_many_arguments)]
pub fn grid_at(
    cx: &mut Context<App>,
    window: &Window,
    id: impl Into<gpui::ElementId>,
    scroll: &gpui::UniformListScrollHandle,
    grid: bool,
    height: f32,
    count: usize,
    insets: (f32, f32, f32),
    build: impl Fn(&mut App, &mut Context<App>, usize) -> Option<AnyElement> + 'static,
) -> AnyElement {
    let (left, right, bottom) = insets;
    let gap = components::grid::gap(window);
    let columns = if grid { 3 } else { 1 };
    let row_height = if grid { height + gap } else { height };
    let total_rows = count.div_ceil(columns);
    let entity = cx.entity();

    uniform_list(id, total_rows, move |range, _window, cx| {
        range
            .filter_map(|slot| {
                let start = slot * columns;
                let end = (start + columns).min(count);
                if start >= end {
                    return None;
                }

                Some(entity.update(cx, |this, cx| {
                    let cards: Vec<AnyElement> = (start..end)
                        .filter_map(|index| build(this, cx, index))
                        .collect();
                    components::grid::row(cards, grid, gap, row_height)
                }))
            })
            .collect()
    })
    .track_scroll(scroll)
    .pl(px(left))
    .pr(px(right))
    .pb(px(bottom))
    .h_full()
    .into_any_element()
}

/// The frame an account or channel page paints: its header, the switcher over
/// the list, and the list filling the rest of the window.
pub fn stack(
    header: impl IntoElement,
    tools: impl IntoElement,
    content: impl IntoElement,
) -> AnyElement {
    div()
        .size_full()
        .flex()
        .flex_col()
        .gap(px(16.0))
        .child(header)
        .child(
            div()
                .flex_1()
                .min_h(px(0.0))
                .flex()
                .flex_col()
                .gap(px(8.0))
                .child(tools)
                .child(content),
        )
        .into_any_element()
}
