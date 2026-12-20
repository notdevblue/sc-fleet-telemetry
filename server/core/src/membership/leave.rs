//! Slot leave. Last opaque buffers stay in place.

use shared_types::SlotId;

use super::room::Room;

impl Room {
    /// Drop one occupant. Marks the slot left when no connections remain.
    pub fn leave(&mut self, slot: SlotId) -> bool {
        if let Some(member) = self.slot_mut(slot) {
            if !member.is_live() {
                return false;
            }
            member.drop_occupant();
            true
        } else {
            false
        }
    }

    pub fn slot_became_empty(&self, slot: SlotId) -> bool {
        self.slot(slot)
            .map(|member| !member.is_live())
            .unwrap_or(true)
    }
}
