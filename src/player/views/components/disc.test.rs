use std::cell::{Cell, RefCell};
use std::rc::Rc;

use gpui::prelude::FluentBuilder as _;
use gpui::{
    Context, InteractiveElement, IntoElement, ParentElement, Pixels, Point, Render, Styled,
    TestAppContext, TouchEvent, TouchId, TouchPhase, VisualTestContext, Window, div, point, px,
    size,
};

use super::Ring;
use crate::shared::ui::views::design::theme;
use crate::shell::views::support::{self, frame};

type Seeks = Rc<RefCell<Vec<(f32, bool)>>>;

struct Probe {
    seeks: Seeks,
    dragging: Rc<Cell<bool>>,
    covered: bool,
}

impl Render for Probe {
    fn render(&mut self, _: &mut Window, _: &mut Context<Self>) -> impl IntoElement {
        let seeks = self.seeks.clone();
        let dragging = self.dragging.clone();
        div()
            .relative()
            .size_full()
            .child(
                div()
                    .debug_selector(|| "disc".to_owned())
                    .size(px(240.0))
                    .child(Ring::new(
                        None,
                        0.25,
                        theme::TEXT,
                        true,
                        dragging.get(),
                        move |value, commit, _, _| {
                            seeks.borrow_mut().push((value, commit));
                            dragging.set(!commit);
                        },
                    )),
            )
            .when(self.covered, |this| {
                this.child(div().absolute().inset_0().occlude())
            })
    }
}

fn touch(phase: TouchPhase, at: Point<Pixels>) -> TouchEvent {
    TouchEvent {
        id: TouchId(1),
        phase,
        position: at,
        ..Default::default()
    }
}

/// The centre of the disc and the radius of the ring its drag reads.
fn ring(cx: &mut VisualTestContext) -> (Point<Pixels>, f32) {
    let bounds = cx.debug_bounds("disc").expect("the disc paints");
    (bounds.center(), bounds.size.width.as_f32() * 0.5 - 4.0)
}

/// A finger from `from` through `via` to `to`, drawn between the press and the
/// release the way a touch moves.
fn drag(cx: &mut VisualTestContext, from: Point<Pixels>, via: Point<Pixels>, to: Point<Pixels>) {
    cx.simulate_event(touch(TouchPhase::Started, from));
    frame(cx);
    cx.simulate_event(touch(TouchPhase::Moved, via));
    cx.simulate_event(touch(TouchPhase::Ended, to));
    cx.run_until_parked();
}

fn probe(cx: &mut TestAppContext, covered: bool) -> (Seeks, &mut VisualTestContext) {
    support::init(cx);

    let seeks = Seeks::default();
    let recorded = seeks.clone();
    let (_view, cx) = cx.add_window_view(move |_, _| Probe {
        seeks: recorded,
        dragging: Rc::new(Cell::new(false)),
        covered,
    });
    cx.run_until_parked();
    cx.simulate_resize(size(px(400.0), px(400.0)));
    cx.run_until_parked();
    (seeks, cx)
}

#[gpui::test]
fn a_touch_drag_on_the_ring_previews_and_commits(cx: &mut TestAppContext) {
    let (seeks, cx) = probe(cx, false);

    let (center, radius) = ring(cx);
    let right = point(center.x + px(radius), center.y);
    let top = point(center.x, center.y - px(radius));
    let left = point(center.x - px(radius), center.y);

    drag(cx, right, top, left);

    let seeks = seeks.borrow();
    assert_eq!(
        seeks.first().copied(),
        Some((0.25, false)),
        "a press on the ring previews its angle: {seeks:?}"
    );
    assert_eq!(
        seeks.last().copied(),
        Some((0.75, true)),
        "the release commits the angle under the finger: {seeks:?}"
    );
}

#[gpui::test]
fn a_touch_drag_on_a_covered_ring_does_not_seek(cx: &mut TestAppContext) {
    let (seeks, cx) = probe(cx, true);

    let (center, radius) = ring(cx);
    let right = point(center.x + px(radius), center.y);

    drag(cx, right, center, center);

    assert!(
        seeks.borrow().is_empty(),
        "a sheet over the disc owns the gesture, the ring must not seek: {seeks:?}"
    );
}

#[gpui::test]
fn a_touch_drag_off_the_ring_does_not_seek(cx: &mut TestAppContext) {
    let (seeks, cx) = probe(cx, false);

    let (center, _) = ring(cx);

    drag(cx, center, center, center);

    assert!(
        seeks.borrow().is_empty(),
        "the center of the disc belongs to the cover, not the ring"
    );
}
