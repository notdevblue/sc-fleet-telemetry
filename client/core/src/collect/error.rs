//! Collection failures that do not inspect game-specific fields.

/// Collection failures that do not inspect game-specific fields.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum CollectError {
    Unavailable,
    Disconnected,
}
