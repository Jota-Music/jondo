use gpui::{AnyElement, Context, IntoElement, Window};

use crate::library::views::pages::home;
use crate::shell::views::App;

pub fn show(app: &mut App, window: &mut Window, cx: &mut Context<App>) -> AnyElement {
    home::following(app, window, cx).into_any_element()
}
