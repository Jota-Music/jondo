use std::cell::Cell;
use std::rc::Rc;

use gpui::prelude::FluentBuilder as _;
use gpui::{
    Context, InteractiveElement, IntoElement, LongPressEvent, ParentElement, Render, Styled,
    TestAppContext, TouchPhase, VisualTestContext, Window, div, point, px,
};

use super::hold;

struct Probe {
    hits: Rc<Cell<usize>>,
    covered: bool,
}

impl Render for Probe {
    fn render(&mut self, _: &mut Window, _: &mut Context<Self>) -> impl IntoElement {
        let hits = self.hits.clone();
        div()
            .relative()
            .size_full()
            .child(
                div()
                    .debug_selector(|| "hold-target".to_owned())
                    .absolute()
                    .left_0()
                    .top_0()
                    .w(px(200.0))
                    .h(px(80.0))
                    .child(hold(move |_, _, _| hits.set(hits.get() + 1))),
            )
            .when(self.covered, |this| {
                this.child(div().absolute().inset_0().occlude())
            })
    }
}

/// The hold target mounted in a window, with the counter its action bumps.
fn probe(cx: &mut TestAppContext, covered: bool) -> (Rc<Cell<usize>>, &mut VisualTestContext) {
    let hits = Rc::new(Cell::new(0));
    let shown = hits.clone();
    let (_, cx) = cx.add_window_view(move |_, _| Probe {
        hits: shown,
        covered,
    });
    cx.run_until_parked();
    (hits, cx)
}

fn press(cx: &mut gpui::VisualTestContext, at: gpui::Point<gpui::Pixels>) {
    for phase in [TouchPhase::Started, TouchPhase::Ended] {
        cx.simulate_event(LongPressEvent {
            phase,
            start_position: at,
            position: at,
        });
    }
}

#[gpui::test]
fn a_long_press_over_the_trigger_runs_its_action(cx: &mut TestAppContext) {
    let (hits, cx) = probe(cx, false);

    let center = cx
        .debug_bounds("hold-target")
        .expect("the trigger paints")
        .center();
    press(cx, center);

    assert_eq!(hits.get(), 1);
}

#[gpui::test]
fn a_long_press_outside_the_trigger_is_ignored(cx: &mut TestAppContext) {
    let (hits, cx) = probe(cx, false);

    press(cx, point(px(600.0), px(400.0)));

    assert_eq!(hits.get(), 0);
}

/// A sheet opens over the row that carries the hold, and the modal occludes
/// it. The press still reaches the window listener, so the trigger has to be
/// asked whether it is the surface under the finger before opening a menu
/// the sheet is covering.
#[gpui::test]
fn a_long_press_on_a_covered_trigger_opens_nothing(cx: &mut TestAppContext) {
    let (hits, cx) = probe(cx, true);

    let center = cx
        .debug_bounds("hold-target")
        .expect("the trigger paints")
        .center();
    press(cx, center);

    assert_eq!(hits.get(), 0);
}
