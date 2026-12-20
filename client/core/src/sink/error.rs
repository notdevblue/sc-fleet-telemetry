//! Failures while accepting a downlink envelope.

/// Sink failures that do not inspect payload meaning.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum SinkError {
    Rejected,
    Closed,
}
