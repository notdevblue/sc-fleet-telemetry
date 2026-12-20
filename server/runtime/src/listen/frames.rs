//! Encode downlink envelopes. Payload meaning is not inspected.

use shared_protocol::{
    control_kind, encode_control, encode_envelope, Channel, ControlMessage, Envelope, Flags,
    MessageKind,
};
use shared_types::{PresenceState, SlotId};

use super::error::ListenError;

pub fn encode_control_frame(
    message: &ControlMessage,
    slot: SlotId,
    seq: u32,
) -> Result<Vec<u8>, ListenError> {
    let payload = encode_control(message)?;
    let envelope = Envelope::from_parts(
        control_kind(message),
        Channel::Ctrl,
        slot,
        seq,
        Flags::empty(),
        payload,
    );
    Ok(encode_envelope(&envelope)?)
}

pub fn presence_frame(
    slot: SlotId,
    state: PresenceState,
    seq: u32,
) -> Result<Vec<u8>, ListenError> {
    encode_control_frame(
        &ControlMessage::Presence {
            member_slot: slot,
            state,
        },
        slot,
        seq,
    )
}

pub fn heartbeat_frame(slot: SlotId, seq: u32) -> Result<Vec<u8>, ListenError> {
    encode_control_frame(&ControlMessage::Heartbeat, slot, seq)
}

pub fn rewrite_uplink(
    mut envelope: Envelope,
    slot: SlotId,
    seq: u32,
) -> Result<Vec<u8>, ListenError> {
    envelope.header.member_slot = slot;
    envelope.header.seq = seq;
    Ok(encode_envelope(&envelope)?)
}

pub fn summary_frame(
    slot: SlotId,
    seq: u32,
    payload: Vec<u8>,
    flags: Flags,
) -> Result<Vec<u8>, ListenError> {
    let envelope = Envelope::from_parts(
        MessageKind::PubSummary,
        Channel::Summary,
        slot,
        seq,
        flags,
        payload,
    );
    Ok(encode_envelope(&envelope)?)
}
