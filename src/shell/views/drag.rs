//! The press-and-target gesture two shelves share: a left press arms the row
//! under the pointer, and a move over another row makes it the drop target.
//!
//! Both the local playlists and the saved rooms hold the taken fields as three
//! slots of their own, so the gesture takes accessors instead of owning state.

use gpui::{Context, MouseDownEvent, MouseMoveEvent, Window};

use super::App;

/// One slot of a drag: the row pressed, the row it left, the row under it.
pub(crate) type Slot = fn(&mut App) -> &mut Option<String>;

/// Arms the drag with the row under the press.
pub(crate) fn arm(
    cx: &Context<App>,
    id: &str,
    pressed: Slot,
) -> impl Fn(&MouseDownEvent, &mut Window, &mut gpui::App) + 'static {
    let id = id.to_owned();
    cx.listener(move |this, event: &MouseDownEvent, _, cx| {
        *pressed(this) = Some(id.clone());
        this.ui.drag_pointer = Some(event.position);
        cx.notify();
    })
}

/// Lift after the same threshold as a track, then repaint only on target changes.
pub(crate) fn target(
    cx: &Context<App>,
    id: &str,
    pressed: Slot,
    from: Slot,
    to: Slot,
) -> impl Fn(&MouseMoveEvent, &mut Window, &mut gpui::App) + 'static {
    let id = id.to_owned();
    cx.listener(move |this, event: &MouseMoveEvent, _, cx| {
        if event.pressed_button != Some(gpui::MouseButton::Left) {
            return;
        }

        let Some(start) = pressed(this).clone() else {
            return;
        };

        if from(this).is_none()
            && this.ui.drag_pointer.is_none_or(|origin| {
                (event.position - origin).magnitude() < crate::shared::ui::views::reorder::DRAG
            })
        {
            return;
        }

        if from(this).as_deref() == Some(start.as_str()) && to(this).as_deref() == Some(id.as_str())
        {
            return;
        }

        *from(this) = Some(start);
        *to(this) = Some(id.clone());
        cx.notify();
    })
}
