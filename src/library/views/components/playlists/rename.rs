use gpui::{AnyElement, Context, IntoElement, Window, div};

use crate::shared::i18n::t;
use crate::shell::views::App;

use super::sheet::{Form, form};

pub(crate) fn rename(app: &mut App, window: &mut Window, cx: &mut Context<App>) -> AnyElement {
    let Some((id, name)) = app.ui.rename.clone() else {
        return div().into_any_element();
    };

    form(
        app,
        window,
        cx,
        Form {
            sheet: "rename-playlist",
            field: "rename",
            title: t("Rename playlist"),
            value: &name,
            submit: "rename-submit",
            label: t("Save"),
            title_size: 18.0,
            pad: 24.0,
        },
        move |this, value, cx| this.rename_playlist(&id, value, cx),
    )
}
