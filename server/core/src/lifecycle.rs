//! Stale / disconnect transitions. Last buffers are kept; values are not zeroed.

use shared_types::PresenceState;

/// Timeouts used to age a slot. Filled from server runtime config.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct StalePolicy {
    pub live_within_secs: u32,
    pub stale_after_secs: u32,
    pub disconnect_after_secs: u32,
}

/// Result of applying the stale policy to idle time.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct StaleTransition {
    pub next: PresenceState,
}

impl StalePolicy {
    pub fn classify(&self, idle_secs: u32) -> StaleTransition {
        let next = if idle_secs >= self.disconnect_after_secs {
            PresenceState::Disconnected
        } else if idle_secs >= self.stale_after_secs {
            PresenceState::Stale
        } else {
            PresenceState::Live
        };
        StaleTransition { next }
    }
}
