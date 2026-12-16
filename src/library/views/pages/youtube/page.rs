use std::time::Duration;

use gpui::{Context, Window};

use crate::catalog::domain::Song;
use crate::shell::views::App;

use super::actions::{parse_video, search, stored, stripped, video_of};
use crate::library::domain::Mode;
use crate::library::views::track::editor_state::Editor;

const LINK_DELAY: Duration = Duration::from_millis(300);
const SEARCH_DELAY: Duration = Duration::from_millis(350);

pub fn open(app: &mut App, cx: &mut Context<App>) {
    let Some(song) = app.player.read(cx).current().cloned() else {
        return;
    };

    edit(app, song, cx);
}

pub fn edit(app: &mut App, song: Song, cx: &mut Context<App>) {
    let video = video_of(&song)
        .or_else(|| stored(app, &song.id, cx))
        .unwrap_or_default();
    app.stop_preview(cx);
    app.close_player();
    app.open_modal();
    app.identify(&song);
    app.editor = Editor {
        song: Some(song),
        load: video.is_empty(),
        link: video,
        ..Default::default()
    };
    app.editor_open = true;
    app.editor_focus = true;
}

pub fn tick(app: &mut App, window: &mut Window, cx: &mut Context<App>) {
    if !app.editor_open {
        return;
    }

    if let Some(at) = app.editor.link_at
        && at.elapsed() >= LINK_DELAY
    {
        let link = stripped(&app.editor.link).to_owned();
        if let Some(id) = parse_video(&link) {
            app.editor.link = id.clone();
            app.set_field("youtube-link", &id, window, cx);
        }

        app.editor.resolving = false;
        app.editor.link_at = None;
    }

    if app.editor.load && app.editor.link.is_empty() {
        let id = app.editor.song.as_ref().map(|song| song.id.clone());
        if let Some(video) = id.and_then(|id| stored(app, &id, cx)) {
            app.editor.link = video.clone();
            app.editor.load = false;
            app.set_field("youtube-link", &video, window, cx);
        }
    }

    if app.editor.mode == Mode::Search
        && let Some(at) = app.editor.search_at
        && at.elapsed() >= SEARCH_DELAY
    {
        app.editor.search_at = None;
        let value = app.editor.search.trim().to_owned();
        submit(app, value, cx);
    }
}

pub(crate) fn submit(app: &mut App, value: String, cx: &mut Context<App>) {
    if value == app.editor.query {
        return;
    }

    app.stop_preview(cx);
    app.editor.query = value.clone();
    app.editor.results.reset();
    app.editor.results.loading = !value.is_empty();
    if !value.is_empty() {
        search(app, value);
    }
}
