//! Collection failures that do not inspect game-specific fields.

/// Collection failures that do not inspect game-specific fields.
#[derive(Debug, Clone, Copy, PartialEq, Eq, thiserror::Error)]
pub enum CollectError {
    #[error("collector unavailable")]
    Unavailable,
    #[error("collector disconnected")]
    Disconnected,
}
