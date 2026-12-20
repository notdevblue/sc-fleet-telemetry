//! Room fan-out onto per-connection outbound queues.

use shared_types::{RoomId, SlotId};

use super::error::ListenError;
use super::hub::Hub;

pub fn broadcast(
    hub: &Hub,
    room_id: &RoomId,
    from: SlotId,
    frame: &[u8],
    include_self: bool,
) -> Result<(), ListenError> {
    let targets = {
        let engine = hub.lock_engine()?;
        engine.broadcast_targets(room_id, from, include_self)?
    };
    fanout(hub, room_id, &targets, frame)
}

pub fn fanout(
    hub: &Hub,
    room_id: &RoomId,
    targets: &[SlotId],
    frame: &[u8],
) -> Result<(), ListenError> {
    let connections = hub.lock_connections()?;
    for conn in connections.iter() {
        if conn.room_id != *room_id {
            continue;
        }
        if targets.iter().any(|slot| *slot == conn.slot) {
            let _ = conn.outbound.send(frame.to_vec());
        }
    }
    Ok(())
}
