use gpui::{AnyElement, Context, IntoElement, Window};

use crate::app::views::App;
use crate::app::views::pages::home;

pub fn show(app: &mut App, window: &mut Window, cx: &mut Context<App>) -> AnyElement {
    home::following(app, window, cx).into_any_element()
}
