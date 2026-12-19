//! Encode control-plane payloads as compact little-endian bytes.

use super::demand::{DetailDemand, DetailSubscribe, DetailUnsubscribe};
use super::error::ControlError;
use super::hello::{HelloPayload, ReauthPayload};
use super::message::ControlMessage;
use super::session::{ErrorCode, Kick, KICK_OR_ERROR_ERROR, KICK_OR_ERROR_KICK};
use crate::frame::MessageKind;
use crate::wire::{write_bytes, write_str, write_u16, write_u32, write_u8};
use shared_types::{PresenceState, SlotId};

/// Envelope kind that carries this control message.
pub fn control_kind(message: &ControlMessage) -> MessageKind {
    match message {
        ControlMessage::Hello(_) => MessageKind::Hello,
        ControlMessage::Reauth(_) => MessageKind::Reauth,
        ControlMessage::Heartbeat => MessageKind::Heartbeat,
        ControlMessage::DetailSubscribe(_) => MessageKind::DetailSubscribe,
        ControlMessage::DetailUnsubscribe(_) => MessageKind::DetailUnsubscribe,
        ControlMessage::DetailDemand(_) => MessageKind::DetailDemand,
        ControlMessage::Kick(_) | ControlMessage::Error { .. } => MessageKind::KickOrError,
        ControlMessage::Presence { .. } => MessageKind::Presence,
    }
}

/// Encode a tagged control message payload. Envelope kind comes from [`control_kind`].
pub fn encode_control(message: &ControlMessage) -> Result<Vec<u8>, ControlError> {
    let mut out = Vec::new();
    match message {
        ControlMessage::Hello(payload) => encode_hello(&mut out, payload)?,
        ControlMessage::Reauth(payload) => encode_reauth(&mut out, payload)?,
        ControlMessage::Heartbeat => {}
        ControlMessage::DetailSubscribe(payload) => encode_slot(&mut out, payload.member_slot),
        ControlMessage::DetailUnsubscribe(payload) => encode_slot(&mut out, payload.member_slot),
        ControlMessage::DetailDemand(payload) => {
            write_u8(&mut out, u8::from(payload.enabled));
        }
        ControlMessage::Kick(payload) => encode_kick(&mut out, payload)?,
        ControlMessage::Error { code } => encode_error(&mut out, *code),
        ControlMessage::Presence { member_slot, state } => {
            encode_presence(&mut out, *member_slot, *state);
        }
    }
    Ok(out)
}

fn encode_hello(out: &mut Vec<u8>, payload: &HelloPayload) -> Result<(), ControlError> {
    write_bytes(out, &payload.ticket)?;
    write_u8(out, payload.client_kind.as_u8());
    write_str(out, &payload.schema_tag)?;
    write_str(out, &payload.client_version)?;
    write_str(out, payload.room_id.as_str())?;
    Ok(())
}

fn encode_reauth(out: &mut Vec<u8>, payload: &ReauthPayload) -> Result<(), ControlError> {
    write_bytes(out, &payload.ticket)
}

fn encode_slot(out: &mut Vec<u8>, slot: SlotId) {
    write_u32(out, slot.raw());
}

fn encode_kick(out: &mut Vec<u8>, payload: &Kick) -> Result<(), ControlError> {
    write_u8(out, KICK_OR_ERROR_KICK);
    write_str(out, payload.room_id.as_str())?;
    write_str(out, &payload.member_id)?;
    Ok(())
}

fn encode_error(out: &mut Vec<u8>, code: ErrorCode) {
    write_u8(out, KICK_OR_ERROR_ERROR);
    write_u16(out, code.as_u16());
}

fn encode_presence(out: &mut Vec<u8>, member_slot: SlotId, state: PresenceState) {
    write_u32(out, member_slot.raw());
    write_u8(out, state.as_u8());
}

/// Encode a drill-down subscribe payload.
pub fn encode_subscribe(payload: DetailSubscribe) -> Vec<u8> {
    let mut out = Vec::with_capacity(4);
    encode_slot(&mut out, payload.member_slot);
    out
}

/// Encode a drill-down unsubscribe payload.
pub fn encode_unsubscribe(payload: DetailUnsubscribe) -> Vec<u8> {
    let mut out = Vec::with_capacity(4);
    encode_slot(&mut out, payload.member_slot);
    out
}

/// Encode a detail demand payload.
pub fn encode_demand(payload: DetailDemand) -> Vec<u8> {
    vec![u8::from(payload.enabled)]
}
