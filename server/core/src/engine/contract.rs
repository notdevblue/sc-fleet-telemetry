//! Room engine contract used by the server composition root.

use super::limits::EngineLimits;
use crate::membership::Room;
use shared_error::Result;
use shared_types::RoomId;

/// Room engine contract used by the server composition root.
pub trait ServerEngine {
    fn limits(&self) -> EngineLimits;
    fn create_room(&mut self, id: RoomId) -> Result<()>;
    fn room(&self, id: &RoomId) -> Option<&Room>;
}
