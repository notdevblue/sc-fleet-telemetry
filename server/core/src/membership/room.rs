//! Room membership, slot assignment, leave, and latest-buffer ownership.

use shared_error::{Error, Result};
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

    /// Reuse a live slot for the same member key, or assign the next slot.
    pub fn join(
        &mut self,
        member_key: String,
        display_name: String,
        max_members: u32,
    ) -> Result<SlotId> {
        if let Some(existing) = self
            .slots
            .iter_mut()
            .find(|slot| slot.member_key == member_key && slot.is_live())
        {
            existing.display_name = display_name;
            existing.add_occupant();
            return Ok(existing.id);
        }

        if self.live_member_count() >= max_members {
            return Err(Error::limit("member limit reached"));
        }

        let id = SlotId::from_raw(self.next_slot);
        self.next_slot = self.next_slot.saturating_add(1);
        self.slots
            .push(MemberSlot::new(id, member_key, display_name));
        Ok(id)
    }

    /// Drop one occupant. Marks the slot left when no connections remain.
    pub fn leave(&mut self, slot: SlotId) -> bool {
        if let Some(member) = self.slot_mut(slot) {
            if !member.is_live() {
                return false;
            }
            member.drop_occupant();
            true
        } else {
            false
        }
    }

    pub fn slot_became_empty(&self, slot: SlotId) -> bool {
        self.slot(slot)
            .map(|member| !member.is_live())
            .unwrap_or(true)
    }

    /// Replace the latest opaque summary for a live slot.
    pub fn store_summary(&mut self, slot: SlotId, bytes: Vec<u8>) -> bool {
        if let Some(member) = self.live_slot_mut(slot) {
            member.last_summary = bytes;
            member.mark_live();
            true
        } else {
            false
        }
    }

    /// Replace the latest opaque detail for a live slot.
    pub fn store_detail(&mut self, slot: SlotId, bytes: Vec<u8>) -> bool {
        if let Some(member) = self.live_slot_mut(slot) {
            member.last_detail = bytes;
            member.mark_live();
            true
        } else {
            false
        }
    }

    fn live_slot_mut(&mut self, slot: SlotId) -> Option<&mut MemberSlot> {
        self.slot_mut(slot).filter(|member| member.is_live())
    }
}
