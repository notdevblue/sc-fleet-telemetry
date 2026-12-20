//! Slot assignment for a joining member.

use shared_types::SlotId;

use super::room::Room;
use super::slot::MemberSlot;
use crate::engine::EngineError;

impl Room {
    /// Reuse a live slot for the same member key, or assign the next slot.
    pub fn join(
        &mut self,
        member_key: String,
        display_name: String,
        max_members: u32,
    ) -> Result<SlotId, EngineError> {
        if let Some(existing) = self
            .slots
            .iter_mut()
            .find(|slot| slot.member_key == member_key && slot.is_live())
        {
            existing.display_name = display_name;
            existing.add_occupant();
            return Ok(existing.id);
        }

        if self.live_member_count() >= max_members {
            return Err(EngineError::MemberLimitReached);
        }

        let id = SlotId::from_raw(self.next_slot);
        self.next_slot = self.next_slot.saturating_add(1);
        self.slots
            .push(MemberSlot::new(id, member_key, display_name));
        Ok(id)
    }
}
