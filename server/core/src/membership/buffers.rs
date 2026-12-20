//! Latest opaque summary and detail buffers. Payloads are not decoded.

use shared_types::SlotId;

use super::room::Room;

impl Room {
    /// Replace the latest opaque summary for a live slot.
    pub fn store_summary(&mut self, slot: SlotId, bytes: Vec<u8>) -> bool {
        if let Some(member) = self.live_slot_mut(slot) {
            member.last_summary = bytes;
            member.mark_live();
            true
        } else {
            false
        }
    }

    /// Replace the latest opaque detail for a live slot.
    pub fn store_detail(&mut self, slot: SlotId, bytes: Vec<u8>) -> bool {
        if let Some(member) = self.live_slot_mut(slot) {
            member.last_detail = bytes;
            member.mark_live();
            true
        } else {
            false
        }
    }

    fn live_slot_mut(&mut self, slot: SlotId) -> Option<&mut super::slot::MemberSlot> {
        self.slot_mut(slot).filter(|member| member.is_live())
    }
}
