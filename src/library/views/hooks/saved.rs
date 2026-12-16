use crate::library::domain::Playlist;
use crate::shared::i18n::t;
use crate::shell::domain::gesture::move_id;
use crate::shell::views::App;

impl App {
    pub fn reorder_shelf(&mut self, from: &str, to: &str, cx: &gpui::App) {
        let mut ids = self.shelf_ids(cx);
        if !move_id(&mut ids, from, to) {
            return;
        }

        self.store.order = ids;
        self.store.order_at = crate::shared::kernel::app::clock::now_ms();
        self.library_changed(cx);
    }

    pub fn is_saved(&self, id: &str) -> bool {
        self.store.saved.iter().any(|playlist| playlist.id == id)
    }

    pub fn toggle_saved(&mut self, playlist: &Playlist, cx: &mut gpui::App) {
        use crate::library::app::saved::{Change, toggle};
        let store = &mut self.store;
        match toggle(
            &mut store.saved,
            &mut store.saved_at,
            &mut store.saved_graves,
            playlist,
        ) {
            Change::Local => return,
            Change::Added => self.notify(t("Added to library")),
            Change::Removed => self.notify(t("Removed from library")),
        }
        self.library_changed(cx);
    }

    pub(crate) fn sync_saved(&mut self, playlist: &Playlist) -> bool {
        crate::library::app::saved::refresh(&mut self.store.saved, playlist)
    }
}
