//! Server engine interface and the in-memory room implementation.

use super::limits::EngineLimits;
use crate::membership::Room;
use shared_types::{RoomId, SlotId};

/// Engine failures that do not inspect payload meaning.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum EngineError {
    RoomLimitReached,
    MemberLimitReached,
    ConnectionLimitReached,
    RoomNotFound,
    SlotNotFound,
    RssSoftLimit,
}

/// Room engine contract used by the server composition root.
pub trait ServerEngine {
    fn limits(&self) -> EngineLimits;
    fn create_room(&mut self, id: RoomId) -> Result<(), EngineError>;
    fn room(&self, id: &RoomId) -> Option<&Room>;
}

/// In-memory room engine used by the local listener.
#[derive(Debug)]
pub struct SkeletonEngine {
    limits: EngineLimits,
    rooms: Vec<Room>,
}

impl SkeletonEngine {
    pub fn new(limits: EngineLimits) -> Self {
        Self {
            limits,
            rooms: Vec::new(),
        }
    }

    pub fn room_mut(&mut self, id: &RoomId) -> Option<&mut Room> {
        self.rooms.iter_mut().find(|room| room.id == *id)
    }

    /// Create the room on first join, then assign a slot.
    pub fn join(
        &mut self,
        room_id: RoomId,
        member_key: String,
        display_name: String,
    ) -> Result<SlotId, EngineError> {
        if self.room(&room_id).is_none() {
            self.create_room(room_id.clone())?;
        }
        let max_members = self.limits.max_members_per_room;
        let room = self.room_mut(&room_id).ok_or(EngineError::RoomNotFound)?;
        room.join(member_key, display_name, max_members)
    }

    pub fn leave(&mut self, room_id: &RoomId, slot: SlotId) -> Result<(), EngineError> {
        let room = self.room_mut(room_id).ok_or(EngineError::RoomNotFound)?;
        if room.leave(slot) {
            Ok(())
        } else {
            Err(EngineError::SlotNotFound)
        }
    }

    pub fn store_summary(
        &mut self,
        room_id: &RoomId,
        slot: SlotId,
        bytes: Vec<u8>,
    ) -> Result<(), EngineError> {
        let room = self.room_mut(room_id).ok_or(EngineError::RoomNotFound)?;
        if room.store_summary(slot, bytes) {
            Ok(())
        } else {
            Err(EngineError::SlotNotFound)
        }
    }

    pub fn broadcast_targets(
        &self,
        room_id: &RoomId,
        from: SlotId,
    ) -> Result<Vec<SlotId>, EngineError> {
        let room = self.room(room_id).ok_or(EngineError::RoomNotFound)?;
        Ok(room.broadcast_targets(from))
    }
}

impl ServerEngine for SkeletonEngine {
    fn limits(&self) -> EngineLimits {
        self.limits
    }

    fn create_room(&mut self, id: RoomId) -> Result<(), EngineError> {
        if self.rooms.iter().any(|room| room.id == id) {
            return Ok(());
        }
        if self.rooms.len() as u32 >= self.limits.max_rooms {
            return Err(EngineError::RoomLimitReached);
        }
        self.rooms.push(Room::new(id, self.limits.tick_hz));
        Ok(())
    }

    fn room(&self, id: &RoomId) -> Option<&Room> {
        self.rooms.iter().find(|room| room.id == *id)
    }
}
