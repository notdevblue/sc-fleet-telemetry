//! Join, leave, buffer replace, and snapshot operations on the room engine.

use super::contract::ServerEngine;
use super::state::RoomEngine;
use crate::delivery::room_targets;
use crate::membership::RoomSnapshot;
use shared_error::{Error, Result};
use shared_types::{RoomId, SlotId};

impl RoomEngine {
    /// Create the room on first join, then assign or reuse a slot.
    pub fn join(
        &mut self,
        room_id: RoomId,
        member_key: String,
        display_name: String,
    ) -> Result<SlotId> {
        if self.room(&room_id).is_none() {
            self.create_room(room_id.clone())?;
        }
        let max_members = self.limits().max_members_per_room;
        let room = self
            .room_mut(&room_id)
            .ok_or_else(|| Error::not_found("room not found"))?;
        room.join(member_key, display_name, max_members)
    }

    /// Drop one connection from a slot. Returns whether the slot is now empty.
    pub fn leave(&mut self, room_id: &RoomId, slot: SlotId) -> Result<bool> {
        let room = self
            .room_mut(room_id)
            .ok_or_else(|| Error::not_found("room not found"))?;
        if !room.leave(slot) {
            return Err(Error::not_found("slot not found"));
        }
        Ok(room.slot_became_empty(slot))
    }

    pub fn store_summary(&mut self, room_id: &RoomId, slot: SlotId, bytes: Vec<u8>) -> Result<()> {
        let room = self
            .room_mut(room_id)
            .ok_or_else(|| Error::not_found("room not found"))?;
        if room.store_summary(slot, bytes) {
            Ok(())
        } else {
            Err(Error::not_found("slot not found"))
        }
    }

    pub fn store_detail(&mut self, room_id: &RoomId, slot: SlotId, bytes: Vec<u8>) -> Result<()> {
        let room = self
            .room_mut(room_id)
            .ok_or_else(|| Error::not_found("room not found"))?;
        if room.store_detail(slot, bytes) {
            Ok(())
        } else {
            Err(Error::not_found("slot not found"))
        }
    }

    pub fn snapshot(&self, room_id: &RoomId) -> Result<RoomSnapshot> {
        let room = self
            .room(room_id)
            .ok_or_else(|| Error::not_found("room not found"))?;
        Ok(room.snapshot())
    }

    pub fn broadcast_targets(
        &self,
        room_id: &RoomId,
        from: SlotId,
        include_self: bool,
    ) -> Result<Vec<SlotId>> {
        let room = self
            .room(room_id)
            .ok_or_else(|| Error::not_found("room not found"))?;
        Ok(room_targets(room, from, include_self))
    }
}
