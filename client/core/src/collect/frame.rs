//! Opaque bytes collected from a source before decoding.

/// Opaque bytes collected from a source before decoding.
#[derive(Debug, Clone, PartialEq, Eq, Default)]
pub struct RawFrame {
    pub bytes: Vec<u8>,
}
