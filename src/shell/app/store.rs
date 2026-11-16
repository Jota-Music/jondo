use crate::music::player::repeat_name;
use crate::shared::music::domain::{Filters, Shelf, Sort};

use super::Jondo;

impl Jondo {
    pub fn shutdown(&mut self, cx: &gpui::Context<Self>) {
        self.store.sync_pending = true;
        self.persist(cx);
        self.store.save_now();
        self.jobs.stop();
    }

    /// The shelves and lists follow the choices the store carries, the way a
    /// launch does, so a merged backup is what the page shows.
    pub fn adopt(&mut self) {
        self.ui.filter = self.store.filters.library.source;
        self.ui.following_filter = self.store.filters.following.source;
        self.ui.playlist_order = self.store.filters.playlist.order;
        self.ui.channel_order = self.store.filters.channel.order;
    }

    /// The app-wide snapshot written before a save. It composes every feature
    /// the store owns, so it lives in the shell, not in settings.
    pub fn persist(&mut self, cx: &gpui::App) {
        let player = self.player.read(cx);
        self.store.volume = player.volume;
        self.store.muted = player.muted;
        self.store.queue = player.queue.songs.clone();
        self.store.queue_index = player.queue.at;
        self.store.position = player.progress;
        self.store.shuffle = player.queue.shuffle;
        self.store.repeat = repeat_name(player.repeat).to_owned();
        self.store.compact = self.ui.compact;
        let filters = Filters {
            library: Shelf {
                source: self.ui.filter,
            },
            following: Shelf {
                source: self.ui.following_filter,
            },
            playlist: Sort {
                order: self.ui.playlist_order,
            },
            channel: Sort {
                order: self.ui.channel_order,
            },
        };
        if filters != self.store.filters {
            self.store.filters = filters;
            self.store.filters_at = crate::shared::kernel::app::clock::now_ms();
        }
        if !self.rooms.read(cx).relay_locked {
            self.store.relay_url = self.rooms.read(cx).relay.trim().to_owned();
            self.store.relay_token = self.rooms.read(cx).token.trim().to_owned();
        }

        self.store.room_code = self.rooms.read(cx).code.clone();
        self.store.room_password = self.rooms.read(cx).password.clone();
        self.save_store();
    }
}
