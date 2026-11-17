use gpui::{
    Context, InteractiveElement, IntoElement, ParentElement, Render, StatefulInteractiveElement,
    Styled, TestAppContext, VisualTestContext, Window, div, px,
};

use crate::shared::ui::views::components::tip::tip;
use crate::shared::ui::views::design::theme;

struct Probe;

impl Render for Probe {
    fn render(&mut self, _: &mut Window, _: &mut Context<Self>) -> impl IntoElement {
        div()
            .size_full()
            .child(
                div()
                    .id("trigger")
                    .debug_selector(|| "trigger".to_owned())
                    .absolute()
                    .top(px(200.0))
                    .left(px(300.0))
                    .w(px(40.0))
                    .h(px(40.0))
                    .tooltip(tip("Reload")),
            )
            .child(
                div()
                    .id("floor")
                    .debug_selector(|| "floor".to_owned())
                    .absolute()
                    .bottom(px(0.0))
                    .left(px(300.0))
                    .w(px(40.0))
                    .h(px(20.0))
                    .tooltip(tip("Reload")),
            )
    }
}

fn frame(cx: &mut VisualTestContext) {
    cx.update(|window, cx| {
        window.draw(cx).clear(cx);
    });
}

fn hover(cx: &mut VisualTestContext, selector: &'static str) -> gpui::Point<gpui::Pixels> {
    let trigger = cx
        .debug_bounds(selector)
        .unwrap_or_else(|| panic!("{selector} was not painted"));
    let at = trigger.center();
    cx.simulate_mouse_move(at, None, Default::default());
    cx.executor()
        .advance_clock(std::time::Duration::from_secs(1));
    cx.run_until_parked();
    frame(cx);
    at
}

#[gpui::test]
fn the_label_centres_under_the_pointer(cx: &mut TestAppContext) {
    cx.update(|cx| {
        gpui_kit::init(cx);
        theme::install(cx);
    });

    let (_view, cx) = cx.add_window_view(|_, _| Probe);
    cx.run_until_parked();
    frame(cx);

    let at = hover(cx, "trigger");
    let label = cx.debug_bounds("tip-label").expect("label painted");
    assert!(
        (label.center().x - at.x).abs() < px(2.0),
        "the label must sit centred on the pointer, not beside it: {:?} vs {at:?}",
        label.center()
    );
    assert!(
        label.top() > at.y,
        "the label must start below the pointer, not over the glyph"
    );
}

#[gpui::test]
fn the_label_flips_above_the_pointer_at_the_window_floor(cx: &mut TestAppContext) {
    cx.update(|cx| {
        gpui_kit::init(cx);
        theme::install(cx);
    });

    let (_view, cx) = cx.add_window_view(|_, _| Probe);
    cx.run_until_parked();
    frame(cx);

    let at = hover(cx, "floor");
    let label = cx.debug_bounds("tip-label").expect("label painted");
    assert!(
        label.bottom() < at.y,
        "a label with no room below must open over the pointer"
    );
}
