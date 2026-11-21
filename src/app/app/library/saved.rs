use crate::app::views::App;
use crate::music::domain::Playlist;
use crate::shared::i18n::t;

impl App {
    pub fn reorder_shelf(&mut self, from: &str, to: &str, cx: &gpui::App) {
        let mut ids = self.shelf_ids(cx);
        let Some(from_index) = ids.iter().position(|id| id == from) else {
            return;
        };

        let Some(to_index) = ids.iter().position(|id| id == to) else {
            return;
        };

        let id = ids.remove(from_index);
        ids.insert(to_index, id);
        self.store.order = ids;
        self.store.order_at = crate::shared::kernel::app::clock::now_ms();
        self.library_changed(cx);
    }

    pub fn is_saved(&self, id: &str) -> bool {
        self.store.saved.iter().any(|playlist| playlist.id == id)
    }

    pub fn toggle_saved(&mut self, playlist: &Playlist, cx: &mut gpui::App) {
        if playlist.is_local() {
            return;
        }

        if let Some(position) = self
            .store
            .saved
            .iter()
            .position(|item| item.id == playlist.id)
        {
            self.store.saved.remove(position);
            self.store.saved_at.remove(&playlist.id);
            self.store.saved_graves.insert(
                playlist.id.clone(),
                crate::shared::kernel::app::clock::now_ms(),
            );
            self.notify(t("Removed from library"));
        } else {
            let mut summary = playlist.clone();
            summary.songs.clear();
            summary.loading = false;
            self.store.saved_at.insert(
                playlist.id.clone(),
                crate::shared::kernel::app::clock::now_ms(),
            );
            self.store.saved.push(summary);
            self.notify(t("Added to library"));
        }

        self.library_changed(cx);
    }

    pub(crate) fn sync_saved(&mut self, playlist: &Playlist) -> bool {
        let Some(saved) = self
            .store
            .saved
            .iter_mut()
            .find(|item| item.id == playlist.id)
        else {
            return false;
        };

        saved.name = playlist.name.clone();
        saved.subtitle = playlist.subtitle.clone();
        saved.cover = playlist.cover.clone();
        saved.covers = playlist.covers.clone();
        saved.owner = playlist.owner.clone();
        saved.track_count = playlist.track_count;
        saved.source = playlist.source;
        true
    }
}
