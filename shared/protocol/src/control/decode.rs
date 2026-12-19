//! Decode control-plane payloads from compact little-endian bytes.

use super::demand::{DetailDemand, DetailSubscribe, DetailUnsubscribe};
use super::error::ControlError;
use super::hello::{ClientKind, HelloPayload, ReauthPayload};
use super::message::ControlMessage;
use super::session::{ErrorCode, Kick, KICK_OR_ERROR_ERROR, KICK_OR_ERROR_KICK};
use crate::frame::MessageKind;
use crate::wire::Reader;
use shared_types::{PresenceState, RoomId, SlotId};

/// Decode a control payload using the envelope message kind.
pub fn decode_control(kind: MessageKind, payload: &[u8]) -> Result<ControlMessage, ControlError> {
    let mut reader = Reader::new(payload);
    let message = match kind {
        MessageKind::Hello => ControlMessage::Hello(decode_hello(&mut reader)?),
        MessageKind::Reauth => ControlMessage::Reauth(decode_reauth(&mut reader)?),
        MessageKind::Heartbeat => ControlMessage::Heartbeat,
        MessageKind::DetailSubscribe => {
            ControlMessage::DetailSubscribe(decode_subscribe_reader(&mut reader)?)
        }
        MessageKind::DetailUnsubscribe => {
            ControlMessage::DetailUnsubscribe(decode_unsubscribe_reader(&mut reader)?)
        }
        MessageKind::DetailDemand => {
            ControlMessage::DetailDemand(decode_demand_reader(&mut reader)?)
        }
        MessageKind::KickOrError => decode_kick_or_error(&mut reader)?,
        MessageKind::Presence => decode_presence(&mut reader)?,
        _ => return Err(ControlError::UnsupportedKind),
    };
    reader.finish()?;
    Ok(message)
}

fn decode_hello(reader: &mut Reader<'_>) -> Result<HelloPayload, ControlError> {
    let ticket = reader.read_bytes()?;
    let client_kind = ClientKind::from_u8(reader.read_u8()?).ok_or(ControlError::InvalidValue)?;
    let schema_tag = reader.read_str()?;
    let client_version = reader.read_str()?;
    let room_id = RoomId::new(reader.read_str()?);
    Ok(HelloPayload {
        ticket,
        client_kind,
        schema_tag,
        client_version,
        room_id,
    })
}

fn decode_reauth(reader: &mut Reader<'_>) -> Result<ReauthPayload, ControlError> {
    Ok(ReauthPayload {
        ticket: reader.read_bytes()?,
    })
}

fn decode_slot(reader: &mut Reader<'_>) -> Result<SlotId, ControlError> {
    Ok(SlotId::from_raw(reader.read_u32()?))
}

fn decode_subscribe_reader(reader: &mut Reader<'_>) -> Result<DetailSubscribe, ControlError> {
    Ok(DetailSubscribe {
        member_slot: decode_slot(reader)?,
    })
}

fn decode_unsubscribe_reader(reader: &mut Reader<'_>) -> Result<DetailUnsubscribe, ControlError> {
    Ok(DetailUnsubscribe {
        member_slot: decode_slot(reader)?,
    })
}

fn decode_demand_reader(reader: &mut Reader<'_>) -> Result<DetailDemand, ControlError> {
    let enabled = match reader.read_u8()? {
        0 => false,
        1 => true,
        _ => return Err(ControlError::InvalidValue),
    };
    Ok(DetailDemand { enabled })
}

fn decode_kick_or_error(reader: &mut Reader<'_>) -> Result<ControlMessage, ControlError> {
    match reader.read_u8()? {
        KICK_OR_ERROR_KICK => Ok(ControlMessage::Kick(Kick {
            room_id: RoomId::new(reader.read_str()?),
            member_id: reader.read_str()?,
        })),
        KICK_OR_ERROR_ERROR => {
            let code = ErrorCode::from_u16(reader.read_u16()?).ok_or(ControlError::InvalidValue)?;
            Ok(ControlMessage::Error { code })
        }
        _ => Err(ControlError::InvalidValue),
    }
}

fn decode_presence(reader: &mut Reader<'_>) -> Result<ControlMessage, ControlError> {
    let member_slot = decode_slot(reader)?;
    let state = PresenceState::from_u8(reader.read_u8()?).ok_or(ControlError::InvalidValue)?;
    Ok(ControlMessage::Presence { member_slot, state })
}

/// Decode a drill-down subscribe payload.
pub fn decode_subscribe(payload: &[u8]) -> Result<DetailSubscribe, ControlError> {
    match decode_control(MessageKind::DetailSubscribe, payload)? {
        ControlMessage::DetailSubscribe(value) => Ok(value),
        _ => Err(ControlError::InvalidValue),
    }
}

/// Decode a drill-down unsubscribe payload.
pub fn decode_unsubscribe(payload: &[u8]) -> Result<DetailUnsubscribe, ControlError> {
    match decode_control(MessageKind::DetailUnsubscribe, payload)? {
        ControlMessage::DetailUnsubscribe(value) => Ok(value),
        _ => Err(ControlError::InvalidValue),
    }
}

/// Decode a detail demand payload.
pub fn decode_demand(payload: &[u8]) -> Result<DetailDemand, ControlError> {
    match decode_control(MessageKind::DetailDemand, payload)? {
        ControlMessage::DetailDemand(value) => Ok(value),
        _ => Err(ControlError::InvalidValue),
    }
}
