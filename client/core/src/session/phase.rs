//! Client session lifecycle phases.

/// Coarse session phase used by the runtime after connect.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum SessionPhase {
    Idle,
    Handshaking,
    Live,
    Closed,
}
