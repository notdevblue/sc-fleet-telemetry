//! Encode a Hello envelope for the first session frame.

use shared_protocol::{
    encode_control, encode_envelope, Channel, ControlMessage, Envelope, Flags, HelloPayload,
    MessageKind,
};
use shared_types::SlotId;

use super::error::ConvertError;

/// Build the Hello wire bytes sent immediately after the WebSocket upgrade.
pub fn hello_bytes(payload: HelloPayload, seq: u32) -> Result<Vec<u8>, ConvertError> {
    let body =
        encode_control(&ControlMessage::Hello(payload)).map_err(|_| ConvertError::Control)?;
    let envelope = Envelope::from_parts(
        MessageKind::Hello,
        Channel::Hello,
        SlotId::UNASSIGNED,
        seq,
        Flags::empty(),
        body,
    );
    encode_envelope(&envelope).map_err(|_| ConvertError::Frame)
}
