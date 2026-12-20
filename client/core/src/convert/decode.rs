//! Decode one downlink envelope from WebSocket binary bytes.

use shared_protocol::{decode_envelope, Envelope};

use super::error::ConvertError;

/// Parse a single WebSocket binary message as a protocol envelope.
pub fn decode_frame(bytes: &[u8]) -> Result<Envelope, ConvertError> {
    decode_envelope(bytes).map_err(|_| ConvertError::Frame)
}
