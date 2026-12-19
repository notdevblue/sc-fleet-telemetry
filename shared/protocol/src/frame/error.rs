//! Envelope encode/decode failures. Payload meaning is never inspected.

/// Failures while reading or writing a wire envelope.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum FrameError {
    Truncated,
    InvalidMagic,
    UnsupportedVersion,
    UnknownKind,
    UnknownChannel,
    HeaderLenMismatch,
    PayloadTooLarge,
    CrcMismatch,
}
