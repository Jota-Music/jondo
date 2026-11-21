use gpui::{
    AnyElement, CursorStyle, IntoElement, ParentElement, ResizeEdge, Styled, Window, canvas, div,
    px,
};

use crate::shared::kernel::app::mutex;
use crate::shared::ui::views::design::theme;

/// What the system gesture bar and the phone navigation reserve at the bottom
/// edge. Overlays anchored to the window bottom must subtract it themselves:
/// absolute children are positioned against the border box, not the shell's
/// padded content box.
pub fn bottom(window: &Window, narrow: bool) -> f32 {
    system(window) + if narrow { theme::NAV_HEIGHT } else { 0.0 }
}

/// What the system bars reserve at the bottom edge, without the keyboard. The
/// shell paints this strip with the page background, so a transparent system
/// navigation bar shows the app colour instead of the sheet sliding out behind
/// it.
pub fn system(window: &Window) -> f32 {
    let (_, inset, _, _) = safe_area();
    system_bottom(f32::from(window.viewport_size().width), inset)
}

/// The keyboard is reported as a growing bottom inset, and the shell must not
/// ride up with it: the bars and the page stay where they are, and only the
/// surface that owns the caret lifts. So the shell keeps the system inset seen
/// before the keyboard, which is the smallest one for a given width.
fn system_bottom(width: f32, bottom: f32) -> f32 {
    use std::sync::Mutex;
    static CACHE: Mutex<Option<(f32, f32)>> = Mutex::new(None);
    let mut cache = mutex::lock(&CACHE);
    match *cache {
        Some((cached_width, cached)) if (cached_width - width).abs() < 1.0 => {
            if bottom > 0.0 && bottom < cached {
                *cache = Some((cached_width, bottom));
                bottom
            } else {
                cached
            }
        }
        _ => {
            *cache = Some((width, bottom));
            bottom
        }
    }
}

/// How much of the window the keyboard covers, in logical pixels. Zero when it
/// is closed. Surfaces holding an editable field lift by this.
pub fn keyboard(window: &Window) -> f32 {
    let (_, bottom, _, _) = safe_area();
    let viewport = window.viewport_size();
    (bottom - system_bottom(f32::from(viewport.width), bottom)).max(0.0)
}

/// The strip sheets are laid over: the shell between the header and the phone
/// navigation, inside the safe area. The keyboard shrinks that strip, so a
/// sheet sized against the window instead overflows it.
pub fn stage(window: &Window) -> f32 {
    let (top, bottom, _, _) = safe_area();
    let viewport = window.viewport_size();
    let narrow = viewport.width < px(768.0);
    let nav = if narrow { theme::NAV_HEIGHT } else { 0.0 };

    (viewport.height - px(top + theme::HEADER_HEIGHT) - px(bottom + nav))
        .as_f32()
        .max(0.0)
}

pub(super) fn safe_area() -> (f32, f32, f32, f32) {
    #[cfg(target_os = "android")]
    {
        use gpui_mobile::android::jni;
        if let Some(window) = jni::platform().and_then(|platform| platform.primary_window()) {
            let insets = window.safe_area_insets_logical();
            return (insets.top, insets.bottom, insets.left, insets.right);
        }
    }

    (0.0, 0.0, 0.0, 0.0)
}

/// How wide the strip that resizes the window is, on every edge.
const EDGE: f32 = 6.0;

/// The window edges, and the cursor each one promises.
///
/// A band only sets the cursor: the press is read at the window level, in the
/// capture phase, so the edge belongs to the window before any element sees it.
/// Reading it from the hit-test tree made the drag depend on what was painted
/// last — a sheet's scrim covers the whole window, and a scrollbar can sit under
/// the strip — while the edge promised a resize it may not have started.
pub(super) fn resize_bands() -> AnyElement {
    fn band(cursor: CursorStyle, area: impl FnOnce(gpui::Div) -> gpui::Div) -> AnyElement {
        area(div().absolute().cursor(cursor)).into_any_element()
    }

    let strip = px(EDGE);

    div()
        .absolute()
        .inset_0()
        .child(band(CursorStyle::ResizeLeftRight, |d| {
            d.left(px(0.0)).top(px(EDGE)).bottom(px(EDGE)).w(strip)
        }))
        .child(band(CursorStyle::ResizeLeftRight, |d| {
            d.right(px(0.0)).top(px(EDGE)).bottom(px(EDGE)).w(strip)
        }))
        .child(band(CursorStyle::ResizeUpDown, |d| {
            d.top(px(0.0)).left(px(EDGE)).right(px(EDGE)).h(strip)
        }))
        .child(band(CursorStyle::ResizeUpDown, |d| {
            d.bottom(px(0.0)).left(px(EDGE)).right(px(EDGE)).h(strip)
        }))
        .child(band(CursorStyle::ResizeUpLeftDownRight, |d| {
            d.left(px(0.0)).top(px(0.0)).w(strip).h(strip)
        }))
        .child(band(CursorStyle::ResizeUpRightDownLeft, |d| {
            d.right(px(0.0)).top(px(0.0)).w(strip).h(strip)
        }))
        .child(band(CursorStyle::ResizeUpRightDownLeft, |d| {
            d.left(px(0.0)).bottom(px(0.0)).w(strip).h(strip)
        }))
        .child(band(CursorStyle::ResizeUpLeftDownRight, |d| {
            d.right(px(0.0)).bottom(px(0.0)).w(strip).h(strip)
        }))
        .child(
            canvas(
                |_, _, _| (),
                move |_, (), window, _cx| {
                    window.on_mouse_event(
                        move |event: &gpui::MouseDownEvent, phase, window, cx| {
                            if phase != gpui::DispatchPhase::Capture
                                || event.button != gpui::MouseButton::Left
                                || window.has_active_prompt()
                            {
                                return;
                            }

                            let Some(edge) = edge_at(event.position, window.viewport_size(), strip)
                            else {
                                return;
                            };

                            window.start_window_resize(edge);
                            // The edge belongs to the window, not to whatever it
                            // is drawn over: a sheet's scrim would otherwise
                            // close itself on a resize the user asked for.
                            cx.stop_propagation();
                        },
                    );
                },
            )
            .absolute()
            .inset_0(),
        )
        .into_any_element()
}

/// The edge a press at `position` grabs, if the pointer is on one. A corner
/// wins over the two edges it joins, so a press there resizes both ways.
fn edge_at(
    position: gpui::Point<gpui::Pixels>,
    size: gpui::Size<gpui::Pixels>,
    band: gpui::Pixels,
) -> Option<ResizeEdge> {
    let left = position.x <= band;
    let right = position.x >= size.width - band;
    let top = position.y <= band;
    let bottom = position.y >= size.height - band;

    match (left, right, top, bottom) {
        (true, _, true, _) => Some(ResizeEdge::TopLeft),
        (_, true, true, _) => Some(ResizeEdge::TopRight),
        (true, _, _, true) => Some(ResizeEdge::BottomLeft),
        (_, true, _, true) => Some(ResizeEdge::BottomRight),
        (true, _, _, _) => Some(ResizeEdge::Left),
        (_, true, _, _) => Some(ResizeEdge::Right),
        (_, _, true, _) => Some(ResizeEdge::Top),
        (_, _, _, true) => Some(ResizeEdge::Bottom),
        _ => None,
    }
}

#[cfg(test)]
mod tests {
    use super::edge_at;
    use gpui::{ResizeEdge, point, px, size};

    #[test]
    fn each_edge_and_corner_resizes_its_own_way() {
        let size = size(px(1000.0), px(800.0));
        let band = px(6.0);
        let at = |x: f32, y: f32| edge_at(point(px(x), px(y)), size, band);

        assert_eq!(at(2.0, 400.0), Some(ResizeEdge::Left));
        assert_eq!(at(998.0, 400.0), Some(ResizeEdge::Right));
        assert_eq!(at(500.0, 2.0), Some(ResizeEdge::Top));
        assert_eq!(at(500.0, 798.0), Some(ResizeEdge::Bottom));
        assert_eq!(at(2.0, 2.0), Some(ResizeEdge::TopLeft));
        assert_eq!(at(998.0, 2.0), Some(ResizeEdge::TopRight));
        assert_eq!(at(2.0, 798.0), Some(ResizeEdge::BottomLeft));
        assert_eq!(at(998.0, 798.0), Some(ResizeEdge::BottomRight));
        assert_eq!(at(500.0, 400.0), None);
    }
}
