//! Decode control-plane payloads from compact little-endian bytes.

use super::demand::{DetailDemand, DetailSubscribe, DetailUnsubscribe};
use super::hello::{ClientKind, HelloPayload, ReauthPayload};
use super::message::ControlMessage;
use super::session::{ErrorCode, Kick, KICK_OR_ERROR_ERROR, KICK_OR_ERROR_KICK};
use crate::frame::MessageKind;
use crate::wire::Reader;
use shared_error::{Error, Result};
use shared_types::{PresenceState, RoomId, SlotId};

/// Decode a control payload using the envelope message kind.
pub fn decode_control(kind: MessageKind, payload: &[u8]) -> Result<ControlMessage> {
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
        _ => return Err(Error::protocol("unsupported control kind")),
    };
    reader.finish()?;
    Ok(message)
}

fn decode_hello(reader: &mut Reader<'_>) -> Result<HelloPayload> {
    let ticket = reader.read_bytes()?;
    let client_kind = ClientKind::from_u8(reader.read_u8()?)
        .ok_or_else(|| Error::protocol("invalid hello client kind"))?;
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

fn decode_reauth(reader: &mut Reader<'_>) -> Result<ReauthPayload> {
    Ok(ReauthPayload {
        ticket: reader.read_bytes()?,
    })
}

fn decode_slot(reader: &mut Reader<'_>) -> Result<SlotId> {
    Ok(SlotId::from_raw(reader.read_u32()?))
}

fn decode_subscribe_reader(reader: &mut Reader<'_>) -> Result<DetailSubscribe> {
    Ok(DetailSubscribe {
        member_slot: decode_slot(reader)?,
    })
}

fn decode_unsubscribe_reader(reader: &mut Reader<'_>) -> Result<DetailUnsubscribe> {
    Ok(DetailUnsubscribe {
        member_slot: decode_slot(reader)?,
    })
}

fn decode_demand_reader(reader: &mut Reader<'_>) -> Result<DetailDemand> {
    let enabled = match reader.read_u8()? {
        0 => false,
        1 => true,
        _ => return Err(Error::protocol("invalid demand flag")),
    };
    Ok(DetailDemand { enabled })
}

fn decode_kick_or_error(reader: &mut Reader<'_>) -> Result<ControlMessage> {
    match reader.read_u8()? {
        KICK_OR_ERROR_KICK => Ok(ControlMessage::Kick(Kick {
            room_id: RoomId::new(reader.read_str()?),
            member_id: reader.read_str()?,
        })),
        KICK_OR_ERROR_ERROR => {
            let code = ErrorCode::from_u16(reader.read_u16()?)
                .ok_or_else(|| Error::protocol("invalid error code"))?;
            Ok(ControlMessage::Error { code })
        }
        _ => Err(Error::protocol("invalid kick or error discriminator")),
    }
}

fn decode_presence(reader: &mut Reader<'_>) -> Result<ControlMessage> {
    let member_slot = decode_slot(reader)?;
    let state = PresenceState::from_u8(reader.read_u8()?)
        .ok_or_else(|| Error::protocol("invalid presence state"))?;
    Ok(ControlMessage::Presence { member_slot, state })
}

/// Decode a drill-down subscribe payload.
pub fn decode_subscribe(payload: &[u8]) -> Result<DetailSubscribe> {
    match decode_control(MessageKind::DetailSubscribe, payload)? {
        ControlMessage::DetailSubscribe(value) => Ok(value),
        _ => Err(Error::protocol("invalid subscribe payload")),
    }
}

/// Decode a drill-down unsubscribe payload.
pub fn decode_unsubscribe(payload: &[u8]) -> Result<DetailUnsubscribe> {
    match decode_control(MessageKind::DetailUnsubscribe, payload)? {
        ControlMessage::DetailUnsubscribe(value) => Ok(value),
        _ => Err(Error::protocol("invalid unsubscribe payload")),
    }
}

/// Decode a detail demand payload.
pub fn decode_demand(payload: &[u8]) -> Result<DetailDemand> {
    match decode_control(MessageKind::DetailDemand, payload)? {
        ControlMessage::DetailDemand(value) => Ok(value),
        _ => Err(Error::protocol("invalid demand payload")),
    }
}
