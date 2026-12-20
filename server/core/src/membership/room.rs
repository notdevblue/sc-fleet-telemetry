//! Room membership and latest-buffer ownership.

use shared_types::{RoomId, SlotId};

use super::slot::MemberSlot;

/// In-memory room. The engine replaces latest buffers; it does not decode them.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Room {
    pub id: RoomId,
    pub tick_hz: u32,
    pub slots: Vec<MemberSlot>,
    pub(crate) next_slot: u32,
}

impl Room {
    pub fn new(id: RoomId, tick_hz: u32) -> Self {
        Self {
            id,
            tick_hz,
            slots: Vec::new(),
            next_slot: 1,
        }
    }

    pub fn slot(&self, id: SlotId) -> Option<&MemberSlot> {
        self.slots.iter().find(|member| member.id == id)
    }

    pub fn slot_mut(&mut self, id: SlotId) -> Option<&mut MemberSlot> {
        self.slots.iter_mut().find(|member| member.id == id)
    }

    pub fn live_member_count(&self) -> u32 {
        self.slots.iter().filter(|member| member.is_live()).count() as u32
    }
}
