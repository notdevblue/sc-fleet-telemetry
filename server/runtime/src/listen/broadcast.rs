//! Room fan-out onto per-connection outbound queues.

use shared_error::{Error, Result};
use shared_types::{RoomId, SlotId};

use super::hub::Hub;

pub fn broadcast(
    hub: &Hub,
    room_id: &RoomId,
    from: SlotId,
    frame: &[u8],
    include_self: bool,
) -> Result<()> {
    let targets = {
        let engine = hub
            .engine
            .lock()
            .map_err(|_| Error::internal("engine lock"))?;
        engine.broadcast_targets(room_id, from, include_self)?
    };
    fanout(hub, room_id, &targets, frame)
}

pub fn fanout(hub: &Hub, room_id: &RoomId, targets: &[SlotId], frame: &[u8]) -> Result<()> {
    let connections = hub
        .connections
        .lock()
        .map_err(|_| Error::internal("conn lock"))?;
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
