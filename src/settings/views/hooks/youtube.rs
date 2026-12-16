use crate::shared::i18n::t;
#[cfg(not(target_os = "android"))]
use crate::shared::platform::desktop::{dialog, downloads};
use crate::shell::{Event, views::App};

impl App {
    pub fn sign_in_youtube(&mut self, draft: &str, cx: &mut gpui::App) -> bool {
        self.adopt_cookies(draft, cx)
    }

    pub(super) fn can_adopt(&self, cookies: &str) -> bool {
        !self.store.youtube_full || crate::catalog::views::adapters::youtube::full(cookies)
    }

    pub(super) fn store_session(&mut self, cookies: &str, cx: &mut gpui::App) {
        self.store.youtube_full = crate::catalog::views::adapters::youtube::full(cookies);
        self.store.youtube_at = crate::shared::kernel::app::clock::now_ms();
        self.store.youtube_cookies = cookies.to_owned();
        self.settings.update(cx, |settings, _| {
            settings.youtube_applied = cookies.to_owned()
        });
        self.youtube.set_session(cookies);
        self.store.sync_pending = true;
        self.persist(cx);
    }

    pub(crate) fn adopt_cookies(&mut self, draft: &str, cx: &mut gpui::App) -> bool {
        self.cookies_error = None;
        let draft = if crate::shared::crypto::session::sealed(draft) {
            let Some(plain) =
                crate::shared::crypto::session::decrypt(&self.store.session_pass, draft).ok()
            else {
                self.cookies_error =
                    Some(t("The session pass does not match that file").to_owned());
                return false;
            };

            plain
        } else {
            draft.to_owned()
        };

        let Some(cookies) = crate::catalog::views::adapters::youtube::parse_cookies(&draft) else {
            self.cookies_error = Some(t("Those cookies have no SAPISID").to_owned());
            return false;
        };

        if !self.can_adopt(&cookies) {
            self.cookies_error = Some(
                t("That session only signs requests; keeping the one that opens your lists")
                    .to_owned(),
            );
            return false;
        }

        self.store_session(&cookies, cx);
        self.load_youtube_library(cx);
        self.notify(t("YouTube session imported"));
        true
    }

    pub(crate) fn refresh_browser(&mut self, retry: bool, _cx: &mut gpui::App) {
        if self.store.youtube_browser.is_empty() {
            return;
        }

        let browser = self.store.youtube_browser.clone();
        self.jobs.blocking(move || {
            Event::BrowserRefresh(
                retry,
                crate::catalog::views::adapters::youtube::cookies(&browser),
            )
        });
    }

    pub(crate) fn rescue(&mut self, cx: &mut gpui::App) {
        let stored = self.store.youtube_cookies.clone();
        self.settings
            .update(cx, |settings, _| settings.youtube_rescue = true);
        self.jobs.blocking(move || {
            Event::Rescue(
                crate::catalog::views::adapters::youtube::available()
                    .into_iter()
                    .find_map(|name| {
                        let cookies =
                            crate::catalog::views::adapters::youtube::cookies(name).ok()?;
                        crate::catalog::views::adapters::youtube::same(&stored, &cookies)
                            .then_some((name, cookies))
                    }),
            )
        });
    }

    pub(crate) fn refresh_cookies(&mut self, raw: &str, cx: &mut gpui::App) -> bool {
        let Some(cookies) = crate::catalog::views::adapters::youtube::parse_cookies(raw) else {
            return false;
        };

        if !self.can_adopt(&cookies) || cookies == self.store.youtube_cookies {
            return false;
        }

        self.cookies_error = None;
        self.store_session(&cookies, cx);
        self.load_youtube_library(cx);
        true
    }

    pub fn ensure_browsers(&mut self, cx: &mut gpui::App) {
        if self.settings.read(cx).browsers_checked || self.settings.read(cx).browsers_loading {
            return;
        }

        self.settings
            .update(cx, |settings, _| settings.browsers_loading = true);
        self.jobs
            .blocking(|| Event::Browsers(crate::catalog::views::adapters::youtube::available()));
    }

    pub fn sign_in_browser(&mut self, browser: &'static str, _cx: &mut gpui::App) {
        if browser.is_empty() || self.cookies_importing {
            return;
        }

        self.cookies_importing = true;
        self.cookies_error = None;
        self.jobs.blocking(move || {
            Event::BrowserCookies(
                browser,
                crate::catalog::views::adapters::youtube::cookies(browser),
            )
        });
    }

    #[cfg(not(target_os = "android"))]
    pub fn import_cookies_file(&mut self, _cx: &mut gpui::App) {
        if self.cookies_importing {
            return;
        }

        self.cookies_importing = true;
        self.cookies_error = None;
        self.jobs.blocking(|| {
            let picked = dialog(|file| {
                file.set_title(t("Import cookies"))
                    .add_filter("Cookies", &["txt", "enc"])
                    .pick_file()
            });
            let Some(path) = picked else {
                return Event::CookiesFile(Ok(String::new()));
            };

            Event::CookiesFile(
                std::fs::read_to_string(&path).map_err(|error| {
                    t("Cannot read that file: {}").replace("{}", &error.to_string())
                }),
            )
        });
    }

    pub(crate) fn expire_youtube(&mut self, cx: &mut gpui::App) {
        self.youtube.set_session("");
        self.library
            .update(cx, |library, _| library.youtube.clear());
        self.settings
            .update(cx, |settings, _| settings.youtube_expired = false);
        self.notify(t("The YouTube session expired. Import it again."));
    }

    pub fn sign_out_youtube(&mut self, cx: &mut gpui::App) {
        self.store.youtube_cookies.clear();
        self.store.youtube_full = false;
        self.store.youtube_browser.clear();
        self.store.youtube_at = crate::shared::kernel::app::clock::now_ms();
        self.youtube.set_session("");
        self.settings
            .update(cx, |settings, _| settings.youtube_applied.clear());
        self.library
            .update(cx, |library, _| library.youtube.clear());
        self.store.sync_pending = true;
        self.persist(cx);
    }

    pub fn export_cookies(&mut self, _cx: &mut gpui::App) {
        if self.store.youtube_cookies.is_empty() {
            self.fail(t("There is no YouTube session to export"));
            return;
        }

        let sealed = !self.store.session_pass.trim().is_empty();
        let (name, body) = if sealed {
            match crate::shared::crypto::session::encrypt(
                self.store.session_pass.trim(),
                &self.store.youtube_cookies,
            ) {
                Ok(sealed) => ("youtube-cookies.enc", sealed),
                Err(error) => {
                    self.fail(error);
                    return;
                }
            }
        } else {
            ("youtube-cookies.txt", self.store.youtube_cookies.clone())
        };

        #[cfg(target_os = "android")]
        {
            let Some(dir) =
                crate::shared::platform::android::data_dir().map(|dir| dir.join("youtube"))
            else {
                self.fail(t("No folder to save the cookies"));
                return;
            };

            if let Err(error) = std::fs::create_dir_all(&dir) {
                self.fail(error.to_string());
                return;
            }

            let path = dir.join(name);
            if let Err(error) = std::fs::write(&path, &body) {
                self.fail(error.to_string());
                return;
            }

            let mime = if sealed {
                "application/octet-stream"
            } else {
                "text/plain"
            };

            match crate::shared::platform::android::share::send(&path, mime, name) {
                Ok(()) => self.notify(t("Cookies shared")),
                Err(error) => self.fail(error),
            }

            return;
        }

        #[cfg(not(target_os = "android"))]
        {
            let Some(dir) = downloads() else {
                self.fail(t("No folder to save the cookies"));
                return;
            };

            let path = dir.join(name);
            match std::fs::write(&path, &body) {
                Ok(()) => {
                    self.notify(t("Cookies saved to {}").replace("{}", &path.display().to_string()))
                }
                Err(error) => self.fail(error.to_string()),
            }
        }
    }

    pub(crate) fn load_youtube_library(&mut self, cx: &mut gpui::App) {
        if !self.youtube.full() {
            return;
        }

        self.settings
            .update(cx, |settings, _| settings.youtube_load += 1);
        let token = self.settings.read(cx).youtube_load;
        let youtube = self.youtube.clone();
        self.jobs
            .spawn(async move { Event::YouTubeLibrary(token, youtube.library().await) });
    }
}
