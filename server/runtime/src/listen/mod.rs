//! Local WebSocket listener. Ticket verify, room join, fan-out, and leave live here.

use std::collections::HashSet;
use std::io::ErrorKind;
use std::net::{TcpListener, TcpStream};
use std::sync::atomic::{AtomicBool, Ordering};
use std::sync::mpsc::{self, Receiver, Sender};
use std::sync::{Arc, Mutex};
use std::thread;
use std::time::{Duration, SystemTime, UNIX_EPOCH};

use server_core::{EngineError, SkeletonEngine};
use shared_auth::{HmacTicketVerifier, TicketRole, TicketVerifier};
use shared_protocol::{
    Channel, ClientKind, Envelope, Flags, HelloPayload, MessageKind, PresencePayload,
    MAX_SUMMARY_PAYLOAD,
};
use shared_types::{PresenceState, RoomId, SlotId};
use tungstenite::{accept, Error as WsError, Message, WebSocket};

use crate::config::ServerConfig;

struct ConnHandle {
    id: u64,
    room_id: RoomId,
    slot: SlotId,
    outbound: Sender<Vec<u8>>,
}

struct Hub {
    engine: Mutex<SkeletonEngine>,
    verifier: HmacTicketVerifier,
    used_jti: Mutex<HashSet<String>>,
    connections: Mutex<Vec<ConnHandle>>,
    next_conn_id: Mutex<u64>,
    hello_timeout: Duration,
}

/// Bind `config.bind` and serve until `shutdown` is set.
pub fn serve(config: ServerConfig, shutdown: Arc<AtomicBool>) -> Result<(), String> {
    serve_with_ready(config, shutdown, None)
}

/// Same as [`serve`], and notify `ready` with the bound address after listen.
pub fn serve_with_ready(
    config: ServerConfig,
    shutdown: Arc<AtomicBool>,
    ready: Option<Sender<std::net::SocketAddr>>,
) -> Result<(), String> {
    let secret = config
        .ticket_secret
        .clone()
        .ok_or_else(|| "ticket secret is not configured".to_string())?;
    let listener =
        TcpListener::bind(&config.bind).map_err(|err| format!("bind {}: {err}", config.bind))?;
    listener
        .set_nonblocking(true)
        .map_err(|err| format!("nonblocking listen: {err}"))?;
    let local = listener
        .local_addr()
        .map_err(|err| format!("local addr: {err}"))?;
    println!("server-runtime listening on {local}");
    if let Some(ready) = ready {
        let _ = ready.send(local);
    }

    let hub = Arc::new(Hub {
        engine: Mutex::new(SkeletonEngine::new(config.limits)),
        verifier: HmacTicketVerifier::new(secret),
        used_jti: Mutex::new(HashSet::new()),
        connections: Mutex::new(Vec::new()),
        next_conn_id: Mutex::new(1),
        hello_timeout: Duration::from_secs(u64::from(config.limits.hello_timeout_secs.max(1))),
    });

    let mut workers = Vec::new();
    while !shutdown.load(Ordering::SeqCst) {
        match listener.accept() {
            Ok((stream, peer)) => {
                if let Err(err) = stream.set_nonblocking(false) {
                    eprintln!("server-runtime: accepted socket: {err}");
                    continue;
                }
                let hub = Arc::clone(&hub);
                let shutdown = Arc::clone(&shutdown);
                workers.push(thread::spawn(move || {
                    if let Err(err) = handle_connection(stream, hub, shutdown) {
                        eprintln!("server-runtime: connection {peer}: {err}");
                    }
                }));
            }
            Err(err) if err.kind() == ErrorKind::WouldBlock => {
                thread::sleep(Duration::from_millis(20));
            }
            Err(err) => return Err(format!("accept: {err}")),
        }
        workers.retain(|worker| !worker.is_finished());
    }

    for worker in workers {
        let _ = worker.join();
    }
    println!("server-runtime stopped");
    Ok(())
}

fn handle_connection(
    stream: TcpStream,
    hub: Arc<Hub>,
    shutdown: Arc<AtomicBool>,
) -> Result<(), String> {
    stream
        .set_read_timeout(Some(hub.hello_timeout))
        .map_err(|err| format!("hello timeout: {err}"))?;
    let _ = stream.set_nodelay(true);
    let mut ws = accept(stream).map_err(|err| format!("websocket handshake: {err}"))?;

    let hello_bytes = read_binary(&mut ws).map_err(|err| format!("hello read: {err}"))?;
    let hello_frame =
        Envelope::decode(&hello_bytes).map_err(|err| format!("hello envelope: {err:?}"))?;
    if hello_frame.header.kind() != Some(MessageKind::Hello) {
        return Err("first frame must be Hello".into());
    }
    let hello = HelloPayload::decode(&hello_frame.payload)
        .map_err(|err| format!("hello payload: {err:?}"))?;

    let now = unix_now();
    let claims = hub
        .verifier
        .verify(&hello.ticket, now, &hello.schema_tag)
        .map_err(|err| format!("ticket rejected: {err:?}"))?;
    if claims.oid != hello.room_id {
        return Err("ticket room does not match Hello".into());
    }
    if !role_allows(claims.role, hello.client_kind) {
        return Err("ticket role does not allow this client kind".into());
    }
    {
        let mut used = hub.used_jti.lock().map_err(|_| "jti lock")?;
        if !used.insert(claims.jti.clone()) {
            return Err("ticket jti already used".into());
        }
    }

    let slot = {
        let mut engine = hub.engine.lock().map_err(|_| "engine lock")?;
        engine
            .join(hello.room_id.clone(), claims.mid.clone(), claims.cs.clone())
            .map_err(engine_error)?
    };

    let (tx, rx) = mpsc::channel();
    let conn_id = {
        let mut next = hub.next_conn_id.lock().map_err(|_| "conn id lock")?;
        let id = *next;
        *next = next.saturating_add(1);
        id
    };
    {
        let mut connections = hub.connections.lock().map_err(|_| "conn lock")?;
        connections.push(ConnHandle {
            id: conn_id,
            room_id: hello.room_id.clone(),
            slot,
            outbound: tx,
        });
    }

    println!(
        "join room={} slot={} kind={:?}",
        hello.room_id.as_str(),
        slot.raw(),
        hello.client_kind
    );

    let presence = presence_frame(slot, PresenceState::Live, 1)?;
    broadcast(&hub, &hello.room_id, slot, &presence, false)?;
    send_binary(&mut ws, &presence)?;

    ws.get_mut()
        .set_read_timeout(Some(Duration::from_millis(50)))
        .map_err(|err| format!("read timeout: {err}"))?;

    let mut seq = 1u32;
    let result = connection_loop(
        &mut ws,
        &rx,
        &hub,
        &hello.room_id,
        slot,
        hello.client_kind,
        &shutdown,
        &mut seq,
    );

    let _ = hub
        .engine
        .lock()
        .map(|mut engine| engine.leave(&hello.room_id, slot));
    {
        if let Ok(mut connections) = hub.connections.lock() {
            connections.retain(|conn| conn.id != conn_id);
        }
    }
    if let Ok(left) = presence_frame(slot, PresenceState::Left, seq.saturating_add(1)) {
        let _ = broadcast(&hub, &hello.room_id, slot, &left, false);
    }
    println!("leave room={} slot={}", hello.room_id.as_str(), slot.raw());
    result
}

fn connection_loop(
    ws: &mut WebSocket<TcpStream>,
    rx: &Receiver<Vec<u8>>,
    hub: &Hub,
    room_id: &RoomId,
    slot: SlotId,
    client_kind: ClientKind,
    shutdown: &AtomicBool,
    seq: &mut u32,
) -> Result<(), String> {
    while !shutdown.load(Ordering::SeqCst) {
        while let Ok(frame) = rx.try_recv() {
            send_binary(ws, &frame)?;
        }
        match ws.read() {
            Ok(Message::Binary(bytes)) => {
                handle_uplink(hub, room_id, slot, client_kind, &bytes, seq)?;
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
    }
    let _ = ws.close(None);
    Ok(())
}

fn handle_uplink(
    hub: &Hub,
    room_id: &RoomId,
    slot: SlotId,
    client_kind: ClientKind,
    bytes: &[u8],
    seq: &mut u32,
) -> Result<(), String> {
    let envelope = Envelope::decode(bytes).map_err(|err| format!("uplink envelope: {err:?}"))?;
    match envelope.header.kind() {
        Some(MessageKind::Heartbeat) => Ok(()),
        Some(MessageKind::PubSummary) => {
            if client_kind != ClientKind::Publisher {
                return Err("viewer cannot publish summary".into());
            }
            if envelope.payload.len() as u32 > MAX_SUMMARY_PAYLOAD {
                return Err("summary payload too large".into());
            }
            if !envelope.header.flags.privacy_applied() {
                return Err("summary missing privacy flag".into());
            }
            {
                let mut engine = hub.engine.lock().map_err(|_| "engine lock")?;
                engine
                    .store_summary(room_id, slot, envelope.payload.clone())
                    .map_err(engine_error)?;
            }
            *seq = seq.saturating_add(1);
            let mut outbound = envelope;
            outbound.header.member_slot = slot;
            outbound.header.seq = *seq;
            let frame = outbound
                .encode()
                .map_err(|err| format!("reencode summary: {err:?}"))?;
            println!(
                "uplink summary room={} slot={} bytes={}",
                room_id.as_str(),
                slot.raw(),
                outbound.payload.len()
            );
            broadcast(hub, room_id, slot, &frame, false)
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

fn broadcast(
    hub: &Hub,
    room_id: &RoomId,
    from: SlotId,
    frame: &[u8],
    include_self: bool,
) -> Result<(), String> {
    let connections = hub.connections.lock().map_err(|_| "conn lock")?;
    for conn in connections.iter() {
        if conn.room_id != *room_id {
            continue;
        }
        if !include_self && conn.slot == from {
            continue;
        }
        let _ = conn.outbound.send(frame.to_vec());
    }
    Ok(())
}

fn presence_frame(slot: SlotId, state: PresenceState, seq: u32) -> Result<Vec<u8>, String> {
    let payload = PresencePayload {
        member_slot: slot,
        state,
    }
    .encode();
    Envelope::from_parts(
        MessageKind::Presence,
        Channel::Ctrl,
        slot,
        seq,
        Flags::empty(),
        payload,
    )
    .encode()
    .map_err(|err| format!("presence encode: {err:?}"))
}

fn read_binary(ws: &mut WebSocket<TcpStream>) -> Result<Vec<u8>, String> {
    loop {
        match ws.read() {
            Ok(Message::Binary(bytes)) => return Ok(bytes),
            Ok(Message::Ping(payload)) => {
                ws.send(Message::Pong(payload))
                    .map_err(|err| format!("pong: {err}"))?;
            }
            Ok(Message::Close(_)) => return Err("closed before hello".into()),
            Ok(_) => {}
            Err(err) => return Err(err.to_string()),
        }
    }
}

fn send_binary(ws: &mut WebSocket<TcpStream>, bytes: &[u8]) -> Result<(), String> {
    ws.send(Message::Binary(bytes.to_vec()))
        .map_err(|err| format!("send: {err}"))
}

fn role_allows(role: TicketRole, kind: ClientKind) -> bool {
    matches!(
        (role, kind),
        (TicketRole::Pub, ClientKind::Publisher)
            | (TicketRole::Sub, ClientKind::Viewer)
            | (TicketRole::Both, _)
    )
}

fn unix_now() -> u64 {
    SystemTime::now()
        .duration_since(UNIX_EPOCH)
        .map(|d| d.as_secs())
        .unwrap_or(0)
}

fn engine_error(err: EngineError) -> String {
    format!("engine: {err:?}")
}
