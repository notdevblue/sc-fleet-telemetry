//! WebSocket upgrade, Hello decode, and HMAC ticket verification.

use std::net::TcpStream;
use std::sync::Arc;

use shared_auth::TicketVerifier;
use shared_protocol::{decode_control, decode_envelope, ClientKind, ControlMessage, MessageKind};
use shared_types::{RoomId, SlotId};

use super::auth::hello_matches_ticket;
use super::clock::unix_now;
use super::error::ListenError;
use super::hub::Hub;
use super::io::{read_binary, LiveSocket};

pub struct Joined {
    pub room_id: RoomId,
    pub slot: SlotId,
    pub client_kind: ClientKind,
    pub schema_tag: String,
}

pub fn upgrade(stream: TcpStream) -> Result<LiveSocket, ListenError> {
    match tungstenite::accept(stream) {
        Ok(ws) => Ok(ws),
        Err(tungstenite::HandshakeError::Failure(err)) => Err(err.into()),
        Err(tungstenite::HandshakeError::Interrupted(_)) => Err(ListenError::HandshakeInterrupted),
    }
}

pub fn accept_hello(ws: &mut LiveSocket, hub: &Arc<Hub>) -> Result<Joined, ListenError> {
    let hello_bytes = read_binary(ws)?;
    let hello_frame = decode_envelope(&hello_bytes)?;
    if hello_frame.header.kind() != Some(MessageKind::Hello) {
        return Err(ListenError::FirstFrameMustBeHello);
    }
    let hello = match decode_control(MessageKind::Hello, &hello_frame.payload)? {
        ControlMessage::Hello(payload) => payload,
        _ => return Err(ListenError::FirstFrameMustBeHello),
    };

    let claims = hub
        .verifier
        .verify(&hello.ticket, unix_now(), &hello.schema_tag)?;
    hello_matches_ticket(&hello, &claims)?;
    hub.remember_jti(claims.jti.clone())?;

    let slot = {
        let mut engine = hub.lock_engine()?;
        engine.admit_connection()?;
        match engine.join(hello.room_id.clone(), claims.mid.clone(), claims.cs.clone()) {
            Ok(slot) => slot,
            Err(err) => {
                engine.release_connection();
                return Err(err.into());
            }
        }
    };

    Ok(Joined {
        room_id: hello.room_id,
        slot,
        client_kind: hello.client_kind,
        schema_tag: hello.schema_tag,
    })
}
