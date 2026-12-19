//! Room membership and latest-buffer ownership.

use super::slot::MemberSlot;

/// Opaque room identifier issued by the auth ticket (`oid`).
#[derive(Debug, Clone, PartialEq, Eq, Hash)]
pub struct RoomId(pub String);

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
