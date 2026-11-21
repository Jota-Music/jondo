use crate::app::{Event, views::App};
use crate::music::domain::ChannelView;
use crate::shared::refresh::AFTER;

impl App {
    pub fn ensure_channel(&mut self, id: &str, cx: &mut gpui::App) {
        if self.catalog.read(cx).channels.waiting(id) {
            return;
        }

        let disk = crate::music::youtube::cached_channel(id);
        if !self.catalog.update(cx, |catalog, _| {
            catalog.channels.paint(id.to_owned(), disk, AFTER)
        }) {
            return;
        }

        self.load_channel(id, cx);
    }

    /// Fetches a channel again over the copy already on screen.
    pub fn reload_channel(&mut self, id: &str, cx: &mut gpui::App) {
        if self.catalog.read(cx).channels.loading(id) {
            return;
        }

        self.load_channel(id, cx);
    }

    fn load_channel(&mut self, id: &str, cx: &mut gpui::App) {
        if !self
            .catalog
            .update(cx, |catalog, _| catalog.channels.fetch(id))
        {
            return;
        }

        let id = id.to_owned();
        let youtube = self.youtube.clone();
        self.jobs.spawn(async move {
            let result = youtube.channel(&id).await;
            Event::YouTubeChannel(id, result)
        });
    }

    pub fn channel(&self, id: &str, cx: &gpui::App) -> Option<ChannelView> {
        self.catalog.read(cx).channels.value(id).cloned()
    }
}
