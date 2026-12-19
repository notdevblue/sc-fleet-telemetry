//! Server-side member slot. Identity and presence types come from shared-types.

use shared_types::{PresenceState, SlotId};

/// One occupied or recently occupied room slot. Buffers stay opaque bytes.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct MemberSlot {
    pub id: SlotId,
    pub member_key: String,
    pub display_name: String,
    pub state: PresenceState,
    pub last_summary: Vec<u8>,
    pub last_detail: Vec<u8>,
}
