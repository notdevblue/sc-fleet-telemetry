//! Local WebSocket session: Hello, mock uplink, and downlink console output.

use std::io::ErrorKind;
use std::net::TcpStream;
use std::sync::atomic::{AtomicBool, Ordering};
use std::sync::Arc;
use std::thread;
use std::time::{Duration, Instant, SystemTime, UNIX_EPOCH};

use adapter_starcitizen::StarCitizenCollector;
use client_core::{
    client_kind_for_publisher, decode_frame, encode_hello, encode_summary, Filter, Normalizer,
    Pipeline, RawFrame,
};
use shared_auth::{sign_ticket, TicketClaims, TicketRole, TICKET_TTL_SECS, TICKET_VERSION};
use shared_protocol::{HelloPayload, MessageKind, PresencePayload, SummaryPayload};
use shared_types::{RoomId, SlotId};
use tungstenite::{client, Error as WsError, HandshakeError, Message};

use crate::config::ClientConfig;

struct PassNormalizer;

impl Normalizer for PassNormalizer {
    type Input = RawFrame;
    type Output = Vec<u8>;

    fn normalize(&self, input: &Self::Input) -> Self::Output {
        input.bytes.clone()
    }
}

struct PassFilter;

impl Filter for PassFilter {
    type Payload = Vec<u8>;

    fn apply(&self, _payload: &mut Self::Payload) {}
}

/// Connect to the relay and run until `stop` is set or the socket closes.
pub fn run_live(config: &ClientConfig, stop: Arc<AtomicBool>) -> Result<(), String> {
    let server = config
        .server
        .as_deref()
        .ok_or_else(|| "server address is required for the live loop".to_string())?;
    let stream = TcpStream::connect(server).map_err(|err| format!("connect {server}: {err}"))?;
    stream
        .set_read_timeout(Some(Duration::from_secs(5)))
        .map_err(|err| format!("handshake timeout: {err}"))?;
    let _ = stream.set_nodelay(true);
    let url = format!("ws://{server}/live");
    let (mut ws, _) = match client(url.as_str(), stream) {
        Ok(pair) => pair,
        Err(HandshakeError::Failure(err)) => {
            return Err(format!("websocket handshake {url}: {err}"))
        }
        Err(HandshakeError::Interrupted(_)) => {
            return Err(format!("websocket handshake interrupted {url}"))
        }
    };
    ws.get_mut()
        .set_read_timeout(Some(Duration::from_millis(50)))
        .map_err(|err| format!("read timeout: {err}"))?;

    let ticket = issue_local_ticket(config)?;
    let hello = HelloPayload {
        ticket,
        client_kind: client_kind_for_publisher(config.publisher),
        schema_tag: config.schema_tag.to_string(),
        client_version: env!("CARGO_PKG_VERSION").to_string(),
        room_id: RoomId::new(config.room_id.clone()),
    };
    let hello_frame = encode_hello(&hello)?;
    ws.send(Message::Binary(hello_frame))
        .map_err(|err| format!("send hello: {err}"))?;

    let mut slot = SlotId::UNASSIGNED;
    let mut seq = 1u32;
    let send_every = Duration::from_millis(250);
    let mut next_send = Instant::now();
    let mut pipeline = Pipeline::new(
        StarCitizenCollector::new(config.mock),
        PassNormalizer,
        PassFilter,
    );

    println!(
        "[{}] connecting server={} room={} role={}",
        config.callsign,
        server,
        config.room_id,
        if config.publisher { "pub" } else { "sub" }
    );

    while !stop.load(Ordering::SeqCst) {
        if config.publisher
            && config.mock
            && Instant::now() >= next_send
            && slot != SlotId::UNASSIGNED
        {
            let payload = pipeline
                .step()
                .map_err(|err| format!("mock collect: {err:?}"))?;
            seq = seq.saturating_add(1);
            let frame = encode_summary(slot, seq, payload.clone())?;
            ws.send(Message::Binary(frame))
                .map_err(|err| format!("send summary: {err}"))?;
            println!(
                "[{}] send summary seq={} {}",
                config.callsign,
                seq,
                String::from_utf8_lossy(&payload)
            );
            next_send = Instant::now() + send_every;
        }

        match ws.read() {
            Ok(Message::Binary(bytes)) => {
                slot = handle_downlink(config, slot, &bytes)?;
            }
            Ok(Message::Ping(payload)) => {
                ws.send(Message::Pong(payload))
                    .map_err(|err| format!("pong: {err}"))?;
            }
            Ok(Message::Close(_)) => break,
            Ok(_) => {}
            Err(WsError::Io(err))
                if err.kind() == ErrorKind::WouldBlock || err.kind() == ErrorKind::TimedOut => {}
            Err(WsError::ConnectionClosed) | Err(WsError::AlreadyClosed) => break,
            Err(err) => return Err(format!("read: {err}")),
        }

        if !config.publisher {
            thread::sleep(Duration::from_millis(10));
        }
    }

    let _ = ws.close(None);
    // Give the server a moment to observe the close and emit leave.
    thread::sleep(Duration::from_millis(50));
    println!("[{}] leave", config.callsign);
    Ok(())
}

fn handle_downlink(
    config: &ClientConfig,
    mut slot: SlotId,
    bytes: &[u8],
) -> Result<SlotId, String> {
    let envelope = decode_frame(bytes)?;
    match envelope.header.kind() {
        Some(MessageKind::Presence) => {
            let presence = PresencePayload::decode(&envelope.payload)
                .map_err(|err| format!("presence: {err:?}"))?;
            if slot == SlotId::UNASSIGNED {
                slot = presence.member_slot;
                println!(
                    "[{}] joined room={} slot={}",
                    config.callsign,
                    config.room_id,
                    slot.raw()
                );
            }
            println!(
                "[{}] recv presence slot={} state={}",
                config.callsign,
                presence.member_slot.raw(),
                presence.state.as_str()
            );
        }
        Some(MessageKind::PubSummary) => {
            let summary = SummaryPayload::decode(&envelope.payload);
            println!(
                "[{}] recv summary slot={} seq={} {}",
                config.callsign,
                envelope.header.member_slot.raw(),
                envelope.header.seq,
                summary.preview()
            );
        }
        Some(other) => {
            println!(
                "[{}] recv kind={other:?} bytes={}",
                config.callsign,
                envelope.payload.len()
            );
        }
        None => return Err("unknown downlink kind".into()),
    }
    Ok(slot)
}

fn issue_local_ticket(config: &ClientConfig) -> Result<Vec<u8>, String> {
    let now = SystemTime::now()
        .duration_since(UNIX_EPOCH)
        .map(|d| d.as_secs())
        .unwrap_or(0);
    let claims = TicketClaims {
        v: TICKET_VERSION,
        mid: config.member_id.clone(),
        oid: RoomId::new(config.room_id.clone()),
        role: if config.publisher {
            TicketRole::Pub
        } else {
            TicketRole::Sub
        },
        cmd: false,
        cs: config.callsign.clone(),
        iat: now,
        exp: now.saturating_add(u64::from(TICKET_TTL_SECS)),
        jti: format!("{}-{}-{}", config.member_id, now, unique_suffix()),
        sch: config.schema_tag.to_string(),
    };
    sign_ticket(config.ticket_secret.as_bytes(), &claims)
        .map_err(|err| format!("sign ticket: {err:?}"))
}

fn unique_suffix() -> u128 {
    SystemTime::now()
        .duration_since(UNIX_EPOCH)
        .map(|d| d.as_nanos())
        .unwrap_or(0)
}
