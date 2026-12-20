//! WebSocket upgrade, Hello decode, and shared ticket admission for Hello and Reauth.

use std::net::TcpStream;
use std::sync::Arc;

use shared_auth::{unix_now_secs, TicketClaims, TicketRole, TicketVerifier};
use shared_error::{Error, Result};
use shared_protocol::{
    decode_control, decode_envelope, ClientKind, ControlMessage, HelloPayload, MessageKind,
    LIVE_WS_PATH,
};
use shared_types::{RoomId, SlotId};
use tungstenite::handshake::server::{ErrorResponse, Request, Response};
use tungstenite::http::StatusCode;

use super::hub::Hub;
use super::io::{read_binary, LiveSocket};

pub struct Joined {
    pub room_id: RoomId,
    pub slot: SlotId,
    pub client_kind: ClientKind,
    pub schema_tag: String,
}

pub fn upgrade(stream: TcpStream) -> Result<LiveSocket> {
    tungstenite::accept_hdr(stream, |request: &Request, response: Response| {
        if request.uri().path() == LIVE_WS_PATH {
            Ok(response)
        } else {
            let mut err = ErrorResponse::new(Some("not found".to_string()));
            *err.status_mut() = StatusCode::NOT_FOUND;
            Err(err)
        }
    })
    .map_err(|err| Error::transport("websocket handshake").with_source(err))
}

pub fn accept_hello(ws: &mut LiveSocket, hub: &Arc<Hub>) -> Result<Joined> {
    let hello_bytes = read_binary(ws)?;
    let hello_frame = decode_envelope(&hello_bytes)?;
    if hello_frame.header.kind() != Some(MessageKind::Hello) {
        return Err(Error::protocol("first frame must be Hello"));
    }
    let hello = match decode_control(MessageKind::Hello, &hello_frame.payload)? {
        ControlMessage::Hello(payload) => payload,
        _ => return Err(Error::protocol("first frame must be Hello")),
    };

    let claims = admit_ticket(
        hub,
        &hello.ticket,
        &hello.schema_tag,
        &hello.room_id,
        hello.client_kind,
    )?;
    join_admitted(hub, hello, claims)
}

/// Verify the ticket, match room / role / schema, then record `jti`.
pub fn admit_ticket(
    hub: &Hub,
    ticket: &[u8],
    schema_tag: &str,
    room_id: &RoomId,
    client_kind: ClientKind,
) -> Result<TicketClaims> {
    let claims = hub.verifier.verify(ticket, unix_now_secs(), schema_tag)?;
    ticket_matches_session(&claims, room_id, schema_tag, client_kind)?;
    hub.remember_jti(claims.jti.clone())?;
    Ok(claims)
}

pub fn can_publish(kind: ClientKind) -> bool {
    kind == ClientKind::Publisher
}

fn join_admitted(hub: &Hub, hello: HelloPayload, claims: TicketClaims) -> Result<Joined> {
    let slot = {
        let mut engine = hub
            .engine
            .lock()
            .map_err(|_| Error::internal("engine lock"))?;
        engine.admit_connection()?;
        match engine.join(hello.room_id.clone(), claims.mid.clone(), claims.cs.clone()) {
            Ok(slot) => slot,
            Err(err) => {
                engine.release_connection();
                return Err(err);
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

fn ticket_matches_session(
    claims: &TicketClaims,
    room_id: &RoomId,
    schema_tag: &str,
    client_kind: ClientKind,
) -> Result<()> {
    if claims.oid != *room_id {
        return Err(Error::auth("ticket room does not match session"));
    }
    if claims.sch != schema_tag {
        return Err(Error::auth("ticket schema does not match session"));
    }
    if !role_allows(claims.role, client_kind) {
        return Err(Error::auth("ticket role does not allow this client kind"));
    }
    Ok(())
}

fn role_allows(role: TicketRole, kind: ClientKind) -> bool {
    matches!(
        (role, kind),
        (TicketRole::Pub, ClientKind::Publisher)
            | (TicketRole::Sub, ClientKind::Viewer)
            | (TicketRole::Both, _)
    )
}
