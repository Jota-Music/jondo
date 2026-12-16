use std::time::{Duration, Instant};

use gpui::{
    AnyElement, Context, Focusable as _, InteractiveElement, IntoElement, ParentElement,
    StatefulInteractiveElement, Styled, Window, div, px,
};

use crate::shared::i18n::t;
use crate::shared::ui::views::components::{field, text};
use crate::shared::ui::views::design::theme;
use crate::shell::views::App;
use crate::shell::views::sheet;

#[allow(clippy::too_many_arguments)]
pub(crate) fn sheet(
    app: &App,
    id: &'static str,
    title: &str,
    title_size: f32,
    closing: Option<Instant>,
    bar: bool,
    window: &mut Window,
    cx: &mut Context<App>,
    body: impl IntoElement,
) -> AnyElement {
    let content = div()
        .flex()
        .flex_col()
        .child(sheet::header(sheet::Header {
            title: Some(title.to_owned().into()),
            subtitle: None,
            icon: None,
            size: title_size,
            detail: None,
        }))
        .child(div().w_full().h(px(1.0)).bg(theme::BORDER))
        .child(body);

    // The picker binds this handle to its scrolling list, so a downward pan
    // only pulls the sheet once that list is back at the top.
    let drift = app.panes.get(id).cloned().unwrap_or_default();

    let sheet = sheet::Sheet::new(
        id,
        closing,
        |this, _, cx| {
            this.ui.closing = Some(Instant::now());
            cx.notify();
        },
        content,
    )
    .bar(bar)
    .at_top(move || drift.offset().y >= gpui::px(0.0));
    sheet.show(window, cx)
}

pub(crate) fn accent_button(
    id: &'static str,
    label: &'static str,
    app: &App,
    on_click: impl Fn(&gpui::ClickEvent, &mut Window, &mut gpui::App) + 'static,
) -> impl IntoElement {
    let fill = app.accent;
    let color = app.binary;
    div()
        .id(id)
        .debug_selector(move || id.to_owned())
        .h(px(40.0))
        .px(px(16.0))
        .flex_none()
        .flex()
        .items_center()
        .justify_center()
        .rounded(px(6.0))
        .bg(fill)
        .cursor_pointer()
        .occlude()
        .hover(move |style| style.bg(theme::mix(fill, theme::SURFACE, 0.25)))
        .on_click(on_click)
        .child(text::weighted(label, 14.0, color, theme::Weight::Medium))
}

pub(crate) fn outline_button(
    id: &'static str,
    label: &'static str,
    _app: &App,
    on_click: impl Fn(&gpui::ClickEvent, &mut Window, &mut gpui::App) + 'static,
) -> impl IntoElement {
    div()
        .id(id)
        .h(px(34.0))
        .px(px(16.0))
        .flex()
        .items_center()
        .justify_center()
        .rounded(px(6.0))
        .border_1()
        .border_color(theme::BORDER)
        .cursor_pointer()
        .occlude()
        .hover(|style| style.bg(theme::ZINC_900))
        .on_click(on_click)
        .child(text::text(label, 14.0, theme::TEXT))
}

pub(crate) fn danger_button(
    id: &'static str,
    label: &'static str,
    _app: &App,
    on_click: impl Fn(&gpui::ClickEvent, &mut Window, &mut gpui::App) + 'static,
) -> impl IntoElement {
    div()
        .id(id)
        .h(px(34.0))
        .px(px(16.0))
        .flex()
        .items_center()
        .justify_center()
        .rounded(px(6.0))
        .bg(theme::DANGER)
        .cursor_pointer()
        .occlude()
        .on_click(on_click)
        .child(text::weighted(
            label,
            14.0,
            theme::rgb(0x000000),
            theme::Weight::Medium,
        ))
}

/// The single-name sheet: a field, a commit button and the focus pulse when it
/// opens. Creating a playlist and renaming one only change the words and what
/// the name is handed to.
pub(crate) struct Form<'a> {
    pub sheet: &'static str,
    pub field: &'static str,
    pub title: &'a str,
    pub value: &'a str,
    pub submit: &'static str,
    pub label: &'static str,
    pub title_size: f32,
    pub pad: f32,
}

pub(crate) fn form(
    app: &mut App,
    window: &mut Window,
    cx: &mut Context<App>,
    form: Form<'_>,
    on_submit: impl Fn(&mut App, &str, &mut Context<App>) + 'static,
) -> AnyElement {
    let field = app.field(form.field, form.value, t("Playlist name"), window, cx);
    if app
        .ui
        .dialog_at
        .is_some_and(|at| at.elapsed() < Duration::from_millis(400))
    {
        field.update(cx, |state, cx| state.focus_handle(cx).focus(window, cx));
    }

    let field_id = form.field;
    let submit = cx.listener(move |this, _: &gpui::ClickEvent, _, cx| {
        let name = this.value(field_id, cx);
        if !name.trim().is_empty() {
            on_submit(this, &name, cx);
            this.ui.closing = Some(Instant::now());
        }

        cx.notify();
    });

    sheet(
        app,
        form.sheet,
        form.title,
        form.title_size,
        app.ui.closing,
        app.player.read(cx).current().is_some(),
        window,
        cx,
        div()
            .p(px(form.pad))
            .flex()
            .gap(px(8.0))
            .child(field::text(&field).flex_1())
            .child(accent_button(form.submit, form.label, app, submit)),
    )
}
