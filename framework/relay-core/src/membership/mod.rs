//! Room membership, slots, and latest-buffer snapshots.

mod room;
mod slot;
mod snapshot;

pub use room::{Room, RoomId};
pub use slot::{MemberSlot, SlotId, SlotState};
pub use snapshot::{RoomSnapshot, SlotSnapshot};
