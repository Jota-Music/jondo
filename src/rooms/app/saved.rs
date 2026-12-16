use crate::rooms::domain::Room;
use crate::shared::kernel::app::clock::now;
pub(crate) fn save_room(rooms: &mut Vec<Room>, mut room: Room) {
    room.code = room.code.trim().to_owned();
    room.relay_url = room.relay_url.trim().to_owned();
    room.name = room.name.trim().to_owned();
    if room.code.is_empty() || room.relay_url.is_empty() {
        return;
    }

    if room.name.is_empty() {
        room.name = room.code.clone();
    }

    if room.saved_at == 0 {
        room.saved_at = now();
    }

    room.id = crate::rooms::domain::room_id(&room.relay_url, &room.code);
    if let Some(existing) = rooms.iter_mut().find(|item| item.id == room.id) {
        *existing = room;
    } else {
        rooms.push(room);
    }
}

pub(crate) fn remove_room(rooms: &mut Vec<Room>, order: &mut Vec<String>, id: &str) {
    rooms.retain(|room| room.id != id);
    order.retain(|item| item != id);
}

/// The saved rooms in the order the shelf shows them. Rooms saved after the
/// last reorder have no entry yet and keep their insertion order at the end.
pub(crate) fn rooms_ordered(rooms: &[Room], order: &[String]) -> Vec<Room> {
    let mut remaining = rooms.to_vec();
    let mut ordered = Vec::with_capacity(remaining.len());
    for id in order {
        if let Some(position) = remaining.iter().position(|room| &room.id == id) {
            ordered.push(remaining.remove(position));
        }
    }

    ordered.extend(remaining);
    ordered
}
