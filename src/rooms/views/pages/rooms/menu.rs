use crate::rooms::domain::{self as rooms, Room};
use crate::shared::i18n::t;
use crate::shared::ui::views::design::icons;
use crate::shell::views::menu::{Command, Item};

pub(crate) fn room_menu(room: &Room, ephemeral: bool, connected: bool) -> Vec<Item> {
    let mut items = vec![if connected {
        Item::new(icons::LOG_OUT, t("Leave room"), Command::RoomLeave)
    } else {
        Item::new(
            icons::LOG_IN,
            t("Join this room"),
            Command::RoomConnect(room.clone()),
        )
    }];
    if ephemeral {
        items.push(Item::new(
            icons::BOOKMARK_PLUS,
            t("Save room"),
            Command::RoomSave,
        ));
    } else {
        items.push(Item::danger(
            icons::TRASH_2,
            t("Remove"),
            Command::RoomRemove(room.id.clone()),
        ));
    }

    // What is shared is the line the paste detector reads back, password
    // included: whoever receives it enters without typing either.
    items.push(Item::new(
        icons::LINK_2,
        t("Share room"),
        Command::Copy(rooms::room_link(&room.code, &room.password)),
    ));

    items
}

#[cfg(test)]
#[path = "menu.test.rs"]
mod tests;
