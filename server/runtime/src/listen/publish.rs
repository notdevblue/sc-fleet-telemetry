//! Store opaque publisher bytes and fan them out to the room.

use shared_error::{Error, Result};
use shared_protocol::{Channel, ClientKind, Envelope, MessageKind};
use shared_types::{RoomId, SlotId};

use super::auth::can_publish;
use super::broadcast::broadcast;
use super::frames::rewrite_uplink;
use super::hub::Hub;

pub fn publish(
    hub: &Hub,
    room_id: &RoomId,
    slot: SlotId,
    client_kind: ClientKind,
    envelope: Envelope,
    seq: &mut u32,
) -> Result<()> {
    if !can_publish(client_kind) {
        return Err(Error::auth("viewer cannot publish"));
    }
    if !envelope.header.flags.privacy_applied() {
        return Err(Error::invalid_input("publish frame missing privacy flag"));
    }

    store_if_needed(hub, room_id, slot, &envelope)?;
    *seq = seq.saturating_add(1);
    let frame = rewrite_uplink(envelope, slot, *seq)?;
    broadcast(hub, room_id, slot, &frame, false)
}

fn store_if_needed(hub: &Hub, room_id: &RoomId, slot: SlotId, envelope: &Envelope) -> Result<()> {
    let kind = envelope.header.kind();
    let channel = envelope.header.channel();
    let mut engine = hub
        .engine
        .lock()
        .map_err(|_| Error::internal("engine lock"))?;
    match (kind, channel) {
        (Some(MessageKind::PubSummary), _)
        | (Some(MessageKind::PubKeyframe), Some(Channel::Summary)) => {
            engine.store_summary(room_id, slot, envelope.payload.clone())
        }
        (Some(MessageKind::PubDetail), _)
        | (Some(MessageKind::PubKeyframe), Some(Channel::Detail)) => {
            engine.store_detail(room_id, slot, envelope.payload.clone())
        }
        _ => Ok(()),
    }
}
