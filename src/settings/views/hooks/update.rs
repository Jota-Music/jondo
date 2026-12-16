use crate::settings::views::updater::{REPO, check, install};
use crate::shell::{Event, views::App};

impl App {
    pub fn install_update(&mut self, cx: &mut gpui::App) {
        let Some(info) = self.settings.read(cx).update.clone() else {
            return;
        };

        if !info.installable {
            crate::shared::platform::links::open(&info.url).ok();
            return;
        }

        if self.updating {
            return;
        }

        self.updating = true;
        let http = reqwest::Client::builder()
            .connect_timeout(std::time::Duration::from_secs(30))
            // A server that sends headers and then goes quiet leaves `chunk()`
            // pending for ever, the button stuck on "updating", and this task
            // holding a worker the relay and YouTube also use.
            .read_timeout(std::time::Duration::from_secs(30))
            .build()
            .unwrap_or_else(|_| self.http.clone());
        self.jobs
            .spawn(async move { Event::Installed(install(&http, &info).await) });
    }

    pub fn ensure_update(&mut self, cx: &mut gpui::App) {
        if self.settings.read(cx).update_checked || REPO.is_none() {
            return;
        }

        self.settings
            .update(cx, |settings, _| settings.update_checked = true);
        let http = self.http.clone();
        self.jobs
            .spawn(async move { Event::Update(check(&http).await) });
    }
}
