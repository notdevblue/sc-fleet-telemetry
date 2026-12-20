//! Control payload codec failures. Token bytes are never included.

/// Failures while encoding or decoding a control payload.
#[derive(Debug, Clone, Copy, PartialEq, Eq, thiserror::Error)]
pub enum ControlError {
    #[error("control payload truncated")]
    Truncated,
    #[error("invalid control value")]
    InvalidValue,
    #[error("control field too long")]
    TooLong,
    #[error("trailing control bytes")]
    TrailingBytes,
    #[error("unsupported control kind")]
    UnsupportedKind,
}
