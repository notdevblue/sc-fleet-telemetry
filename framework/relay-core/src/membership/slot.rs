//! Member slot identity and presence state.

/// Slot index inside a room. Zero means unassigned.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Default)]
pub struct SlotId(pub u32);

/// Presence of a slot as seen by viewers.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum SlotState {
    Live,
    Stale,
    Disconnected,
    Left,
}

/// One occupied or recently occupied room slot. Buffers stay opaque bytes.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct MemberSlot {
    pub id: SlotId,
    pub member_key: String,
    pub display_name: String,
    pub state: SlotState,
    pub last_summary: Vec<u8>,
    pub last_detail: Vec<u8>,
}
