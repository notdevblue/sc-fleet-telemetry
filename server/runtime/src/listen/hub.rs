//! Shared listener state: rooms, join/leave, snapshot, fan-out, and ticket replay.

use std::collections::HashSet;
use std::sync::mpsc::Sender;
use std::sync::Mutex;
use std::time::Duration;

use server_core::RoomEngine;
use shared_auth::HmacTicketVerifier;
use shared_error::{Error, Result};
use shared_protocol::{Channel, ClientKind, Envelope, Flags, MessageKind};
use shared_types::{PresenceState, RoomId, SlotId};

use super::frames::{presence_frame, rewrite_uplink, summary_frame};
use super::handshake::can_publish;
use super::io::{send_binary, LiveSocket};
use super::session::next_seq;
use crate::config::ServerConfig;

pub struct ConnHandle {
    pub id: u64,
    pub room_id: RoomId,
    pub slot: SlotId,
    pub outbound: Sender<Vec<u8>>,
}

pub struct Hub {
    pub engine: Mutex<RoomEngine>,
    pub verifier: HmacTicketVerifier,
    pub used_jti: Mutex<HashSet<String>>,
    pub connections: Mutex<Vec<ConnHandle>>,
    next_conn_id: Mutex<u64>,
    pub hello_timeout: Duration,
    pub session_read_timeout: Duration,
}

impl Hub {
    pub fn from_config(config: &ServerConfig) -> Result<Self> {
        let secret = config.require_ticket_secret()?;
        Ok(Self {
            engine: Mutex::new(RoomEngine::new(config.limits)),
            verifier: HmacTicketVerifier::new(secret),
            used_jti: Mutex::new(HashSet::new()),
            connections: Mutex::new(Vec::new()),
            next_conn_id: Mutex::new(1),
            hello_timeout: Duration::from_secs(u64::from(config.limits.hello_timeout_secs.max(1))),
            session_read_timeout: config.session_read_timeout,
        })
    }

    pub fn next_id(&self) -> Result<u64> {
        let mut next = self
            .next_conn_id
            .lock()
            .map_err(|_| Error::internal("conn id lock"))?;
        let id = *next;
        *next = next.saturating_add(1);
        Ok(id)
    }

    pub fn remember_jti(&self, jti: String) -> Result<()> {
        let mut used = self
            .used_jti
            .lock()
            .map_err(|_| Error::internal("jti lock"))?;
        if !used.insert(jti) {
            return Err(Error::conflict("ticket jti already used"));
        }
        Ok(())
    }
}

pub fn send_join_snapshot(
    ws: &mut LiveSocket,
    hub: &Hub,
    room_id: &RoomId,
    slot: SlotId,
    seq: &mut u32,
) -> Result<()> {
    let snapshot = {
        let engine = hub
            .engine
            .lock()
            .map_err(|_| Error::internal("engine lock"))?;
        engine.snapshot(room_id)?
    };

    let live = presence_frame(slot, PresenceState::Live, next_seq(seq))?;
    send_binary(ws, &live)?;

    for member in snapshot.slots {
        let presence = presence_frame(member.slot, member.state, next_seq(seq))?;
        send_binary(ws, &presence)?;
        if !member.summary.is_empty() {
            let flags = Flags::empty().with(Flags::PRIVACY_APPLIED);
            let summary = summary_frame(member.slot, next_seq(seq), member.summary, flags)?;
            send_binary(ws, &summary)?;
        }
    }
    Ok(())
}

pub fn leave_room(hub: &Hub, room_id: &RoomId, slot: SlotId, conn_id: u64, seq: &mut u32) {
    let emptied = hub
        .engine
        .lock()
        .ok()
        .and_then(|mut engine| {
            engine.release_connection();
            engine.leave(room_id, slot).ok()
        })
        .unwrap_or(false);

    if let Ok(mut connections) = hub.connections.lock() {
        connections.retain(|conn| conn.id != conn_id);
    }

    if emptied {
        if let Ok(left) = presence_frame(slot, PresenceState::Left, next_seq(seq)) {
            let _ = broadcast(hub, room_id, slot, &left, false);
        }
    }
    println!("leave room={} slot={}", room_id.as_str(), slot.raw());
}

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
    let frame = rewrite_uplink(envelope, slot, next_seq(seq))?;
    broadcast(hub, room_id, slot, &frame, false)
}

pub fn broadcast(
    hub: &Hub,
    room_id: &RoomId,
    from: SlotId,
    frame: &[u8],
    include_self: bool,
) -> Result<()> {
    let targets = {
        let engine = hub
            .engine
            .lock()
            .map_err(|_| Error::internal("engine lock"))?;
        engine.broadcast_targets(room_id, from, include_self)?
    };
    fanout(hub, room_id, &targets, frame)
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

fn fanout(hub: &Hub, room_id: &RoomId, targets: &[SlotId], frame: &[u8]) -> Result<()> {
    let connections = hub
        .connections
        .lock()
        .map_err(|_| Error::internal("conn lock"))?;
    for conn in connections.iter() {
        if conn.room_id != *room_id {
            continue;
        }
        if targets.iter().any(|slot| *slot == conn.slot) {
            let _ = conn.outbound.send(frame.to_vec());
        }
    }
    Ok(())
}
