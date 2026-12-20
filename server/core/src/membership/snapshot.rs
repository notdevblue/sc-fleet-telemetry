//! Snapshot and tick payloads assembled from latest opaque buffers.

use shared_types::{PresenceState, RoomId, SlotId};

use super::room::Room;

/// Latest summary bytes for one slot.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct SlotSnapshot {
    pub slot: SlotId,
    pub state: PresenceState,
    pub summary: Vec<u8>,
}

/// Room snapshot handed to a newly joined viewer.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct RoomSnapshot {
    pub room_id: RoomId,
    pub tick_hz: u32,
    pub slots: Vec<SlotSnapshot>,
}

impl Room {
    /// Copy live slot summaries for a joining viewer. Bytes stay opaque.
    pub fn snapshot(&self) -> RoomSnapshot {
        RoomSnapshot {
            room_id: self.id.clone(),
            tick_hz: self.tick_hz,
            slots: self
                .slots
                .iter()
                .filter(|member| member.is_live())
                .map(|member| SlotSnapshot {
                    slot: member.id,
                    state: member.state,
                    summary: member.last_summary.clone(),
                })
                .collect(),
        }
    }
}
