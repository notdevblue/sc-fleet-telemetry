//! Select live room slots that should receive a broadcast.

use shared_types::SlotId;

use crate::membership::Room;

/// Live slots in `room` that should receive a frame from `from`.
pub fn room_targets(room: &Room, from: SlotId, include_self: bool) -> Vec<SlotId> {
    room.slots
        .iter()
        .filter(|member| member.is_live())
        .filter(|member| include_self || member.id != from)
        .map(|member| member.id)
        .collect()
}
