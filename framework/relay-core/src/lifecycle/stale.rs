//! Stale / disconnect transitions. Last buffers are kept; values are not zeroed.

use crate::membership::SlotState;

/// Timeouts used to age a slot. Filled from relay config.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct StalePolicy {
    pub live_within_secs: u32,
    pub stale_after_secs: u32,
    pub disconnect_after_secs: u32,
}

/// Result of applying the stale policy to idle time.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct StaleTransition {
    pub next: SlotState,
}

impl StalePolicy {
    pub fn classify(&self, idle_secs: u32) -> StaleTransition {
        let next = if idle_secs >= self.disconnect_after_secs {
            SlotState::Disconnected
        } else if idle_secs >= self.stale_after_secs {
            SlotState::Stale
        } else {
            SlotState::Live
        };
        StaleTransition { next }
    }
}
