//! Room membership and latest-buffer ownership.

use shared_types::{PresenceState, RoomId, SlotId};

use super::slot::MemberSlot;
use crate::engine::EngineError;

/// In-memory room. The engine replaces latest buffers; it does not decode them.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Room {
    pub id: RoomId,
    pub tick_hz: u32,
    pub slots: Vec<MemberSlot>,
    next_slot: u32,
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

    /// Assign the next slot to a joining member.
    pub fn join(
        &mut self,
        member_key: String,
        display_name: String,
        max_members: u32,
    ) -> Result<SlotId, EngineError> {
        if self.live_member_count() >= max_members {
            return Err(EngineError::MemberLimitReached);
        }
        let id = SlotId::from_raw(self.next_slot);
        self.next_slot = self.next_slot.saturating_add(1);
        self.slots.push(MemberSlot {
            id,
            member_key,
            display_name,
            state: PresenceState::Live,
            last_summary: Vec::new(),
            last_detail: Vec::new(),
        });
        Ok(id)
    }

    /// Mark a slot left. Last summary bytes stay in place.
    pub fn leave(&mut self, slot: SlotId) -> bool {
        if let Some(member) = self.slots.iter_mut().find(|member| member.id == slot) {
            member.state = PresenceState::Left;
            true
        } else {
            false
        }
    }

    /// Replace the latest opaque summary for a live slot.
    pub fn store_summary(&mut self, slot: SlotId, bytes: Vec<u8>) -> bool {
        if let Some(member) = self.slots.iter_mut().find(|member| member.id == slot) {
            if member.state == PresenceState::Left {
                return false;
            }
            member.last_summary = bytes;
            member.state = PresenceState::Live;
            true
        } else {
            false
        }
    }

    pub fn live_member_count(&self) -> u32 {
        self.slots
            .iter()
            .filter(|member| member.state != PresenceState::Left)
            .count() as u32
    }

    /// Other live slots that should receive a broadcast from `from`.
    pub fn broadcast_targets(&self, from: SlotId) -> Vec<SlotId> {
        self.slots
            .iter()
            .filter(|member| member.id != from && member.state != PresenceState::Left)
            .map(|member| member.id)
            .collect()
    }
}
