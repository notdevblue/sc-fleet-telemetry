//! Server engine interface and an empty skeleton implementation.

use super::limits::EngineLimits;
use crate::membership::Room;
use shared_types::RoomId;

/// Engine failures that do not inspect payload meaning.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum EngineError {
    RoomLimitReached,
    MemberLimitReached,
    ConnectionLimitReached,
    RoomNotFound,
    RssSoftLimit,
}

/// Room engine contract used by the server composition root.
pub trait ServerEngine {
    fn limits(&self) -> EngineLimits;
    fn create_room(&mut self, id: RoomId) -> Result<(), EngineError>;
    fn room(&self, id: &RoomId) -> Option<&Room>;
}

/// Empty engine used until sockets and fan-out are implemented.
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
}

impl ServerEngine for SkeletonEngine {
    fn limits(&self) -> EngineLimits {
        self.limits
    }

    fn create_room(&mut self, id: RoomId) -> Result<(), EngineError> {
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
