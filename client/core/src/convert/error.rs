//! Frame conversion failures at the client foundation boundary.

/// Encode or decode failures for session frames.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum ConvertError {
    Control,
    Frame,
}
