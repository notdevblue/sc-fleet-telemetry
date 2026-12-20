//! Encode a filtered uplink sample into a wire envelope.

use shared_protocol::{encode_envelope, Envelope, Flags};
use shared_types::SlotId;

use crate::collect::UplinkSample;

use super::error::ConvertError;

/// Convert one source sample into publisher uplink bytes.
pub fn uplink_bytes(
    slot: SlotId,
    seq: u32,
    sample: &UplinkSample,
) -> Result<Vec<u8>, ConvertError> {
    let mut flags = Flags::empty();
    if sample.privacy_applied {
        flags = flags.with(Flags::PRIVACY_APPLIED);
    }
    let envelope = Envelope::from_parts(
        sample.kind,
        sample.channel,
        slot,
        seq,
        flags,
        sample.payload.clone(),
    );
    encode_envelope(&envelope).map_err(|_| ConvertError::Frame)
}
