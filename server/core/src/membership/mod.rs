//! Room membership, slots, and latest-buffer snapshots.

mod room;
mod slot;
mod snapshot;

pub use room::Room;
pub use slot::MemberSlot;
pub use snapshot::{RoomSnapshot, SlotSnapshot};
