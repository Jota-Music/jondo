use std::cell::RefCell;
use std::collections::HashMap;

use crate::shared::ui::views::design::theme;

use gpui::{
    App, Bounds, CursorStyle, Element, ElementId, GlobalElementId, Hitbox, HitboxBehavior,
    InspectorElementId, IntoElement, LayoutId, MouseButton, MouseDownEvent, MouseMoveEvent,
    MouseUpEvent, Pixels, TouchDragEvent, TouchPhase,
    Point, Position, Style, Window, fill, point, relative, size,
};
use gpui_kit::base::ScrollbarHandle;

const GUTTER: f32 = 15.0;
const THUMB: f32 = 8.0;
const INSET: f32 = 3.5;
const RADIUS: f32 = 4.0;
const MIN: f32 = 40.0;

thread_local! {
    /// Where the pointer took the thumb, by bar: a drag follows the point it
    /// grabbed instead of snapping the thumb under the cursor.
    static GRAB: RefCell<HashMap<&'static str, Pixels>> = RefCell::new(HashMap::new());
    /// Whether the pointer was inside the thumb on the last move, so a move
    /// only asks for a frame when the colour can change.
    static HOVER: RefCell<HashMap<&'static str, bool>> = RefCell::new(HashMap::new());
}

/// Over the ambient glow a near-black thumb disappears into the tint, so it
/// turns translucent white and reads whatever is behind it. With the glow off
/// the surface is flat and the dark thumb is the quieter one.
fn thumb(hover: bool) -> gpui::Rgba {
    match (super::ambient(), hover) {
        (true, false) => theme::white(0.18),
        (true, true) => theme::white(0.38),
        (false, false) => theme::SCROLL_THUMB,
        (false, true) => theme::ZINC_600,
    }
}

/// The bar's own element. It owns hover, the drag and the cursor so the
/// scrollbar can respect the layer it is painted in: every hit test goes
/// through its hitbox, which an overlay above the page occludes, and no event
/// reaches a bar that is not the top one. The kit's bar reads raw bounds for
/// touch and wheel marks, which is how a sheet's bar used to move the page's.
pub fn bar<H: ScrollbarHandle + Clone>(id: &'static str, handle: &H) -> impl IntoElement {
    Bar {
        id,
        handle: handle.clone(),
    }
}

struct Bar<H> {
    id: &'static str,
    handle: H,
}

impl<H: ScrollbarHandle + Clone> IntoElement for Bar<H> {
    type Element = Self;

    fn into_element(self) -> Self::Element {
        self
    }
}

/// The thumb's place in the bar, the same map the kit uses: the track is the
/// full gutter, the thumb keeps a minimum length and the inset from both ends.
struct Shape {
    hitbox: Hitbox,
    inset: Pixels,
    length: Pixels,
    travel: Pixels,
    extent: Pixels,
    start: Pixels,
    thumb: Bounds<Pixels>,
}

impl<H: ScrollbarHandle + Clone> Element for Bar<H> {
    type RequestLayoutState = ();
    type PrepaintState = Option<Shape>;

    fn id(&self) -> Option<ElementId> {
        Some(ElementId::Name(format!("scroll-bar-{}", self.id).into()))
    }

    fn source_location(&self) -> Option<&'static std::panic::Location<'static>> {
        None
    }

    fn request_layout(
        &mut self,
        _: Option<&GlobalElementId>,
        _: Option<&InspectorElementId>,
        window: &mut Window,
        cx: &mut App,
    ) -> (LayoutId, Self::RequestLayoutState) {
        let mut style = Style {
            position: Position::Absolute,
            ..Default::default()
        };
        style.inset.top = theme::unit(0.0).into();
        style.inset.right = theme::unit(0.0).into();
        style.size.width = theme::unit(GUTTER).into();
        style.size.height = relative(1.0).into();
        (window.request_layout(style, None, cx), ())
    }

    fn prepaint(
        &mut self,
        _: Option<&GlobalElementId>,
        _: Option<&InspectorElementId>,
        bounds: Bounds<Pixels>,
        _: &mut Self::RequestLayoutState,
        window: &mut Window,
        _: &mut App,
    ) -> Self::PrepaintState {
        // The bar spans the scroll container, so its height is the viewport the
        // scrollbar needs; content that fits paints nothing and takes no event.
        let track = bounds.size.height;
        let content = self.handle.content_size().height;
        if track <= Pixels::ZERO || content <= track {
            GRAB.with(|grab| grab.borrow_mut().remove(self.id));
            HOVER.with(|hover| hover.borrow_mut().remove(self.id));
            return None;
        }

        let hitbox = window.insert_hitbox(bounds, HitboxBehavior::Normal);
        let inset = theme::unit(INSET);
        let logical = (track / content * track)
            .max(theme::unit(MIN))
            .min(track);
        let inset = inset.min(logical / 2.0);
        let length = logical - inset * 2.0;
        let travel = track - logical;
        let extent = content - track;
        let offset = self.handle.offset().y;
        let start = inset + travel * (-offset / extent).clamp(0.0, 1.0);
        let thumb = Bounds::new(
            point(
                bounds.origin.x + bounds.size.width - inset - theme::unit(THUMB),
                bounds.origin.y + start,
            ),
            size(theme::unit(THUMB), length),
        );

        Some(Shape {
            hitbox,
            inset,
            length,
            travel,
            extent,
            start,
            thumb,
        })
    }

    fn paint(
        &mut self,
        _: Option<&GlobalElementId>,
        _: Option<&InspectorElementId>,
        _: Bounds<Pixels>,
        _: &mut Self::RequestLayoutState,
        shape: &mut Self::PrepaintState,
        window: &mut Window,
        _cx: &mut App,
    ) {
        let Some(shape) = shape else {
            return;
        };

        let id = self.id;
        let hitbox = shape.hitbox.clone();
        let hovered = shape.hitbox.is_hovered(window);
        // The grab, not a pointer capture, is what says a drag is in flight: a
        // repaint gives every hitbox a new id, so a captured id would not name
        // this bar on the next frame and the closed fist would never show.
        let dragging = GRAB.with(|grab| grab.borrow().contains_key(id));
        let on_thumb = hovered && shape.thumb.contains(&window.mouse_position());

        // A hand over the bar says it can be used; while the thumb is being
        // dragged the window owns the closed fist, so a fast drag that outruns
        // the bar cannot drop it for a frame.
        if dragging {
            window.set_window_cursor_style(CursorStyle::ClosedHand);
        } else if hovered {
            window.set_cursor_style(CursorStyle::OpenHand, &hitbox);
        }

        window.paint_quad(
            fill(shape.thumb, thumb(on_thumb || dragging)).corner_radii(theme::unit(RADIUS)),
        );

        let view = window.current_view();
        let handle = self.handle.clone();
        let thumb = shape.thumb;
        let inset = shape.inset;
        let length = shape.length;
        let travel = shape.travel;
        let extent = shape.extent;
        let start = shape.start;

        // A press on the thumb grabs it and follows the pointer; a press on the
        // track moves the thumb there. The press is ours: it must not reach the
        // row or control under the gutter.
        window.on_mouse_event({
            let handle = handle.clone();
            let hitbox = hitbox.clone();
            move |event: &MouseDownEvent, phase, window, cx| {
                if !phase.bubble() || !hitbox.is_hovered(window) {
                    return;
                }

                cx.stop_propagation();
                let local = event.position.y - hitbox.bounds.origin.y;
                if local >= start && local <= start + length {
                    GRAB.with(|grab| grab.borrow_mut().insert(id, local - start));
                    handle.start_drag();
                } else {
                    handle.set_offset(offset(
                        handle.offset(),
                        local,
                        length / 2.0,
                        inset,
                        travel,
                        extent,
                    ));
                }

                cx.notify(view);
            }
        });

        window.on_mouse_event({
            let handle = handle.clone();
            let hitbox = hitbox.clone();
            move |event: &MouseMoveEvent, phase, window, cx| {
                if !phase.bubble() {
                    return;
                }

                // The pointer leaving the bar while the button is held keeps
                // the drag: only the release, or a move with no button down,
                // ends it.
                let grab = GRAB.with(|grab| grab.borrow().get(id).copied());
                if grab.is_some() && event.pressed_button != Some(MouseButton::Left) {
                    GRAB.with(|grab| grab.borrow_mut().remove(id));
                    handle.end_drag();
                    cx.notify(view);
                    return;
                }

                if let Some(grab) = grab {
                    let local = event.position.y - hitbox.bounds.origin.y;
                    handle.set_offset(offset(
                        handle.offset(),
                        local,
                        grab,
                        inset,
                        travel,
                        extent,
                    ));
                    cx.notify(view);
                }

                let lit = hitbox.is_hovered(window) && thumb.contains(&event.position);
                let changed = HOVER.with(|hover| {
                    let mut hover = hover.borrow_mut();
                    let changed = hover.get(id).copied() != Some(lit);
                    hover.insert(id, lit);
                    changed
                });
                if changed {
                    cx.notify(view);
                }
            }
        });

        // A finger takes the thumb when it starts on it. The touch hit test is
        // taken at the start position, so a bar under a sheet is not hovered
        // and leaves the drag to the bar on top; claiming it is what keeps the
        // pan from scrolling the content instead.
        window.on_mouse_event({
            let handle = handle.clone();
            let hitbox = hitbox.clone();
            move |event: &TouchDragEvent, phase, window, cx| {
                if !phase.bubble() {
                    return;
                }

                if event.phase == TouchPhase::Started {
                    if !hitbox.is_hovered(window) {
                        return;
                    }

                    let local = event.start_position.y - hitbox.bounds.origin.y;
                    if local < start || local > start + length {
                        return;
                    }

                    GRAB.with(|grab| grab.borrow_mut().insert(id, local - start));
                    handle.start_drag();
                    window.prevent_default();
                    cx.notify(view);
                    return;
                }

                let Some(grab) = GRAB.with(|grab| grab.borrow().get(id).copied()) else {
                    return;
                };

                match event.phase {
                    TouchPhase::Moved => {
                        let local = event.position.y - hitbox.bounds.origin.y;
                        handle.set_offset(offset(
                            handle.offset(),
                            local,
                            grab,
                            inset,
                            travel,
                            extent,
                        ));
                        window.prevent_default();
                        cx.notify(view);
                    }
                    TouchPhase::Ended | TouchPhase::Cancelled => {
                        GRAB.with(|grab| grab.borrow_mut().remove(id));
                        handle.end_drag();
                        cx.notify(view);
                    }
                    TouchPhase::Started => {}
                }
            }
        });

        window.on_mouse_event({
            let handle = handle.clone();
            move |_: &MouseUpEvent, phase, _, cx| {
                if !phase.bubble() {
                    return;
                }

                if GRAB.with(|grab| grab.borrow_mut().remove(id)).is_some() {
                    handle.end_drag();
                    cx.notify(view);
                }
            }
        });
    }
}

/// The scroll offset that puts `local`, a point measured from the bar's top,
/// where it is on the track. `grab` is the point inside the thumb the drag
/// holds, so the thumb keeps the place the pointer took.
fn offset(
    current: Point<Pixels>,
    local: Pixels,
    grab: Pixels,
    inset: Pixels,
    travel: Pixels,
    extent: Pixels,
) -> Point<Pixels> {
    if travel <= Pixels::ZERO {
        return current;
    }

    let target = ((local - inset - grab) / travel).clamp(0.0, 1.0);
    point(current.x, -(extent * target))
}
