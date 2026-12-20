//! Engine failures that do not inspect payload meaning.

/// Engine failures that do not inspect payload meaning.
#[derive(Debug, Clone, Copy, PartialEq, Eq, thiserror::Error)]
pub enum EngineError {
    #[error("room limit reached")]
    RoomLimitReached,
    #[error("member limit reached")]
    MemberLimitReached,
    #[error("connection limit reached")]
    ConnectionLimitReached,
    #[error("room not found")]
    RoomNotFound,
    #[error("slot not found")]
    SlotNotFound,
    #[error("rss soft limit reached")]
    RssSoftLimit,
}
