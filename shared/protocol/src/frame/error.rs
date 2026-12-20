//! Envelope encode/decode failures. Payload meaning is never inspected.

/// Failures while reading or writing a wire envelope.
#[derive(Debug, Clone, Copy, PartialEq, Eq, thiserror::Error)]
pub enum FrameError {
    #[error("frame truncated")]
    Truncated,
    #[error("invalid frame magic")]
    InvalidMagic,
    #[error("unsupported protocol version")]
    UnsupportedVersion,
    #[error("unknown message kind")]
    UnknownKind,
    #[error("unknown channel")]
    UnknownChannel,
    #[error("header length mismatch")]
    HeaderLenMismatch,
    #[error("payload too large")]
    PayloadTooLarge,
    #[error("crc mismatch")]
    CrcMismatch,
}
