//! Snapshot and tick payloads assembled from latest opaque buffers.

use shared_types::{PresenceState, RoomId, SlotId};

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
