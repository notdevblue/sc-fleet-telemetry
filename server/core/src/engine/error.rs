//! Engine failures that do not inspect payload meaning.

/// Engine failures that do not inspect payload meaning.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum EngineError {
    RoomLimitReached,
    MemberLimitReached,
    ConnectionLimitReached,
    RoomNotFound,
    SlotNotFound,
    RssSoftLimit,
}
