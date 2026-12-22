//! Tick routing, fan-out planning, and per-connection backpressure.

use shared_types::SlotId;

/// What to do when a viewer send queue is full.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum BackpressureAction {
    /// Keep only the newest tick.
    DropOlderTicks,
    /// Events and snapshots are not dropped; close the viewer if their queue fills.
    CloseSlowViewer,
}

/// Bounded outbound queue for one connection.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct SendQueue {
    pub capacity_bytes: u32,
    pub queued_bytes: u32,
}

impl SendQueue {
    pub fn new(capacity_bytes: u32) -> Self {
        Self {
            capacity_bytes,
            queued_bytes: 0,
        }
    }

    pub fn would_exceed(&self, additional: u32) -> bool {
        self.queued_bytes.saturating_add(additional) > self.capacity_bytes
    }
}

/// Slots included in one room tick.
#[derive(Debug, Clone, PartialEq, Eq, Default)]
pub struct FanoutPlan {
    pub tick_seq: u64,
    pub changed_slots: Vec<SlotId>,
    pub full_refresh: bool,
}
