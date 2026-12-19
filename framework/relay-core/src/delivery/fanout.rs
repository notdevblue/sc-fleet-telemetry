//! Per-tick fan-out plan. Slow viewers must not block room tick generation.

use crate::membership::SlotId;

/// Slots included in one room tick.
#[derive(Debug, Clone, PartialEq, Eq, Default)]
pub struct FanoutPlan {
    pub tick_seq: u64,
    pub changed_slots: Vec<SlotId>,
    pub full_refresh: bool,
}
