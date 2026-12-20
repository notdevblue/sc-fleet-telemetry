//! Connection teardown: drop membership, release the slot, notify the room.

use shared_types::PresenceState;

use super::broadcast::broadcast;
use super::frames::presence_frame;
use super::handshake::Joined;
use super::hub::Hub;

pub fn leave_room(hub: &Hub, joined: &Joined, conn_id: u64, seq: u32) {
    let emptied = hub
        .engine
        .lock()
        .ok()
        .and_then(|mut engine| {
            engine.release_connection();
            engine.leave(&joined.room_id, joined.slot).ok()
        })
        .unwrap_or(false);

    if let Ok(mut connections) = hub.connections.lock() {
        connections.retain(|conn| conn.id != conn_id);
    }

    if emptied {
        if let Ok(left) = presence_frame(joined.slot, PresenceState::Left, seq.saturating_add(1)) {
            let _ = broadcast(hub, &joined.room_id, joined.slot, &left, false);
        }
    }
    println!(
        "leave room={} slot={}",
        joined.room_id.as_str(),
        joined.slot.raw()
    );
}
