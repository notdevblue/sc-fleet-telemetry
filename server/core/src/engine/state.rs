//! In-memory room engine state: rooms, connection count, and limits.

use super::contract::ServerEngine;
use super::error::EngineError;
use super::limits::EngineLimits;
use crate::membership::Room;
use shared_types::RoomId;

/// In-memory room engine used by the WebSocket listener.
#[derive(Debug)]
pub struct RoomEngine {
    limits: EngineLimits,
    rooms: Vec<Room>,
    connections: u32,
}

impl RoomEngine {
    pub fn new(limits: EngineLimits) -> Self {
        Self {
            limits,
            rooms: Vec::new(),
            connections: 0,
        }
    }

    pub fn room_mut(&mut self, id: &RoomId) -> Option<&mut Room> {
        self.rooms.iter_mut().find(|room| room.id == *id)
    }

    pub fn connection_count(&self) -> u32 {
        self.connections
    }

    pub fn admit_connection(&mut self) -> Result<(), EngineError> {
        if self.connections >= self.limits.max_connections {
            return Err(EngineError::ConnectionLimitReached);
        }
        self.connections = self.connections.saturating_add(1);
        Ok(())
    }

    pub fn release_connection(&mut self) {
        self.connections = self.connections.saturating_sub(1);
    }
}

impl ServerEngine for RoomEngine {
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
