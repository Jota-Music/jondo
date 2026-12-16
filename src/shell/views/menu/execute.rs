use gpui::{ClipboardItem, Context, Window};

use crate::shared::i18n::t;
use crate::shell::views::App;

use super::Command;

/// The press every menu row answers: close the panel, then run the command on
/// the app it was opened for.
pub(super) fn click(
    cx: &Context<App>,
    command: Command,
) -> impl Fn(&gpui::ClickEvent, &mut Window, &mut gpui::App) + 'static {
    cx.listener(move |this, _: &gpui::ClickEvent, window, cx| {
        this.close_menu();
        execute(command.clone(), this, window, cx);
        cx.notify();
    })
}

pub(crate) fn execute(command: Command, app: &mut App, window: &mut Window, cx: &mut Context<App>) {
    match command {
        Command::Play(songs, index) => app.play_list(songs, index, cx),
        Command::Toggle => app.toggle(cx),
        Command::Enqueue(songs) => app.enqueue(songs, cx),
        Command::Pick(songs) => {
            app.open_modal();
            app.ui.picker = Some(songs);
        }
        Command::Select(songs) => app.select_all(&songs),
        Command::Clear => app.clear_selection(),
        Command::SelectOne(id, index) => app.select_single(&id, index),
        Command::ToggleOne(id, index) => app.select_toggle(&id, index),
        Command::Remove(playlist, ids) => {
            app.open_modal();
            app.ui.removing = Some((playlist, ids));
        }
        Command::Edit(song) => crate::library::views::pages::youtube::edit(app, song, cx),
        Command::Copy(link) => {
            app.remember_clipboard(&link);
            cx.write_to_clipboard(ClipboardItem::new_string(link));
            app.notify(t("Link copied."));
        }
        Command::QueuePlay(index) => {
            app.player.update(cx, |player, _| player.queue.at = index);
            app.play_current(cx);
        }
        Command::QueueDown(index) => {
            app.player
                .update(cx, |player, _| player.queue.move_song(index, index + 1));
            app.persist(cx);
        }
        Command::QueueSnap(index) => {
            app.player
                .update(cx, |player, _| player.queue.move_after_current(index));
            app.persist(cx);
        }
        Command::QueueRemove(index) => {
            app.unqueue(index, cx);
        }
        Command::PlaylistPlay(id) => app.play_playlist(&id, cx),
        Command::AlbumPlay(id) => app.play_album(&id, cx),
        Command::PlaylistSave(playlist) => app.toggle_saved(&playlist, cx),
        Command::Follow(artist) => app.toggle_follow(&artist, cx),
        Command::PlaylistRename(id, name) => {
            app.open_modal();
            app.ui.rename = Some((id, name.clone()));
            app.set_field("rename", &name, window, cx);
        }
        Command::PlaylistDelete(id) => {
            app.open_modal();
            app.ui.confirm = Some(id);
        }
        Command::RoomConnect(room) => app.join_room(&room, cx),
        Command::RoomLeave => app.stop_room(cx),
        Command::RoomSave => app.save_current_room(cx),
        Command::RoomRemove(id) => {
            app.open_modal();
            app.rooms_ui.confirm = Some(id);
        }
        Command::Open(route) => app.open(route, cx),
        Command::SearchType(kind) => {
            app.pages.search.search_type = kind;
            app.refresh_search_placeholder(window, cx);
            app.focus_search(window, cx);
        }
        Command::PlaylistOrder(order) => {
            app.pages.playlist.order = order;
            app.persist(cx);
        }
        Command::ChannelOrder(order) => {
            app.pages.channel.order = order;
            app.persist(cx);
        }
        Command::Locale(locale) => app.set_locale(locale, cx),
        Command::Browser(browser) => app.store.youtube_browser = browser,
        Command::Interval(minutes) => app.set_sync_interval(minutes, cx),
        Command::Mute => {
            app.toggle_mute(cx);
            app.notify_shell(cx);
        }
    }
}
