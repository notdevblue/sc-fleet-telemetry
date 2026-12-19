//! Room membership and latest-buffer ownership.

use shared_types::RoomId;

use super::slot::MemberSlot;

/// In-memory room. The engine replaces latest buffers; it does not decode them.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Room {
    pub id: RoomId,
    pub tick_hz: u32,
    pub slots: Vec<MemberSlot>,
}

impl Room {
    pub fn new(id: RoomId, tick_hz: u32) -> Self {
        Self {
            id,
            tick_hz,
            slots: Vec::new(),
        }
    }
}
