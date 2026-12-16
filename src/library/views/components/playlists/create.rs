use gpui::{AnyElement, Context, Window};

use crate::shared::i18n::t;
use crate::shell::views::App;

use super::sheet::{Form, form};

pub(crate) fn create(app: &mut App, window: &mut Window, cx: &mut Context<App>) -> AnyElement {
    form(
        app,
        window,
        cx,
        Form {
            sheet: "create-playlist",
            field: "create",
            title: t("New playlist"),
            value: "",
            submit: "create-submit",
            label: t("Create"),
            title_size: 14.0,
            pad: 16.0,
        },
        |this, name, cx| this.create_playlist(name, cx),
    )
}
