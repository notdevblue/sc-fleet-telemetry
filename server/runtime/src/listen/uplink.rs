//! Decode publisher uplink frames and hand opaque bytes to the engine.

use shared_auth::TicketVerifier;
use shared_protocol::{decode_control, decode_envelope, ClientKind, ControlMessage, MessageKind};
use shared_types::{RoomId, SlotId};

use super::frames::heartbeat_frame;
use super::hub::Hub;
use super::io::{send_binary, LiveSocket};
use super::publish::publish;

pub fn handle_uplink(
    ws: &mut LiveSocket,
    hub: &Hub,
    room_id: &RoomId,
    slot: SlotId,
    client_kind: ClientKind,
    schema_tag: &str,
    bytes: &[u8],
    seq: &mut u32,
) -> Result<(), String> {
    let envelope = decode_envelope(bytes).map_err(|err| format!("uplink envelope: {err:?}"))?;
    match envelope.header.kind() {
        Some(MessageKind::Heartbeat) => {
            *seq = seq.saturating_add(1);
            send_binary(ws, &heartbeat_frame(slot, *seq)?)
        }
        Some(MessageKind::Reauth) => handle_reauth(hub, room_id, schema_tag, &envelope.payload),
        Some(kind) if is_publish_kind(kind) => {
            publish(hub, room_id, slot, client_kind, envelope, seq)
        }
        Some(other) => {
            eprintln!(
                "server-runtime: ignoring kind {other:?} from slot {}",
                slot.raw()
            );
            Ok(())
        }
        None => Err("unknown message kind".into()),
    }
}

fn is_publish_kind(kind: MessageKind) -> bool {
    matches!(
        kind,
        MessageKind::PubSummary
            | MessageKind::PubEvent
            | MessageKind::PubDetail
            | MessageKind::PubKeyframe
    )
}

fn handle_reauth(
    hub: &Hub,
    room_id: &RoomId,
    schema_tag: &str,
    payload: &[u8],
) -> Result<(), String> {
    let ticket = match decode_control(MessageKind::Reauth, payload)
        .map_err(|err| format!("reauth payload: {err:?}"))?
    {
        ControlMessage::Reauth(payload) => payload.ticket,
        _ => return Err("reauth payload mismatch".into()),
    };
    let claims = hub
        .verifier
        .verify(&ticket, super::clock::unix_now(), schema_tag)
        .map_err(|err| format!("reauth rejected: {err:?}"))?;
    if claims.oid != *room_id {
        return Err("reauth room mismatch".into());
    }
    hub.remember_jti(claims.jti)
}
