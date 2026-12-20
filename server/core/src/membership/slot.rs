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
    pub occupants: u32,
}

impl MemberSlot {
    pub fn new(id: SlotId, member_key: String, display_name: String) -> Self {
        Self {
            id,
            member_key,
            display_name,
            state: PresenceState::Live,
            last_summary: Vec::new(),
            last_detail: Vec::new(),
            occupants: 1,
        }
    }

    pub fn is_live(&self) -> bool {
        self.state != PresenceState::Left
    }

    pub fn mark_live(&mut self) {
        if self.state != PresenceState::Left {
            self.state = PresenceState::Live;
        }
    }

    pub fn mark_left(&mut self) {
        self.state = PresenceState::Left;
    }

    pub fn add_occupant(&mut self) {
        self.occupants = self.occupants.saturating_add(1);
        self.mark_live();
    }

    /// Drop one occupant. Returns true when the slot becomes empty.
    pub fn drop_occupant(&mut self) -> bool {
        self.occupants = self.occupants.saturating_sub(1);
        if self.occupants == 0 {
            self.mark_left();
            true
        } else {
            false
        }
    }
}
