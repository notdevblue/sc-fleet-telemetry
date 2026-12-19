//! Control payload codec failures. Token bytes are never included.

/// Failures while encoding or decoding a control payload.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum ControlError {
    Truncated,
    InvalidValue,
    TooLong,
    TrailingBytes,
    UnsupportedKind,
}
