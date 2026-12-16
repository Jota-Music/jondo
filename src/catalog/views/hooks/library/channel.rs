use crate::library::domain::ChannelView;
use crate::shell::{Event, views::App};
impl App {
    pub fn ensure_channel(&mut self, id: &str, cx: &mut gpui::App) {
        self.ensure_entity(
            id,
            |catalog| &catalog.channels,
            |catalog| &mut catalog.channels,
            crate::catalog::views::adapters::youtube::cached_channel(id),
            Self::load_channel,
            cx,
        );
    }

    /// Fetches a channel again over the copy already on screen.
    pub fn reload_channel(&mut self, id: &str, cx: &mut gpui::App) {
        self.reload_entity(id, |catalog| &catalog.channels, Self::load_channel, cx);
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
        self.entity(id, |catalog| &catalog.channels, cx)
    }
}
