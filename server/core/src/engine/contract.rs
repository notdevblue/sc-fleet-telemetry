//! Room engine contract used by the server composition root.

use super::error::EngineError;
use super::limits::EngineLimits;
use crate::membership::Room;
use shared_types::RoomId;

/// Room engine contract used by the server composition root.
pub trait ServerEngine {
    fn limits(&self) -> EngineLimits;
    fn create_room(&mut self, id: RoomId) -> Result<(), EngineError>;
    fn room(&self, id: &RoomId) -> Option<&Room>;
}
