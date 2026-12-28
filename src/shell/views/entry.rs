use gpui::{AppContext as _, TaskExt as _, WindowOptions};

use crate::shell::views::App;

/// Called by `android-activity` on a dedicated native thread once the library
/// is loaded. Blocks for the lifetime of the activity: the platform drives the
/// event loop, and the closure runs when the native surface exists.
#[unsafe(no_mangle)]
fn android_main(app: android_activity::AndroidApp) {
    crate::shared::logs::install();
    gpui_mobile::android::jni::install_panic_hook();
    crate::settings::views::storage::use_home_from_env();

    let _platform = gpui_mobile::android::jni::init_platform(&app);
    let Some(shared) = gpui_mobile::android::jni::shared_platform() else {
        log::error!("jondo: platform unavailable");
        return;
    };

    gpui::Application::with_platform(shared.into_rc())
        .with_assets(gpui_kit::assets::Assets)
        .run(|cx: &mut gpui::App| {
            gpui_kit::init(cx);
            crate::shared::ui::views::design::theme::install(cx);
            crate::shell::platform::media::install();

            let options = WindowOptions {
                titlebar: None,
                window_decorations: None,
                ..Default::default()
            };

            gpui_kit::open_window(options, cx, |window, cx| {
                let view = cx.new(|cx| App::new(window, cx));
                let closing = view.clone();
                cx.on_app_quit(move |cx| {
                    closing.update(cx, |this, cx| this.shutdown(cx));
                    std::future::ready(())
                })
                .detach();
                view
            })
            .detach_and_log_err(cx);
        });
}
