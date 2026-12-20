//! Publisher and subscriber handshake, mock publish, and broadcast receive.

use adapter_starcitizen::{MockTelemetrySource, SCHEMA_TAG};
use client_runtime::{ClientConfig, LiveSession};
use shared_auth::TicketRole;
use shared_protocol::ClientKind;

use super::target::session_target;
use super::tickets::issue_ticket;
use crate::config::{
    DemoConfig, DEMO_PUB_CS, DEMO_PUB_JTI, DEMO_PUB_MID, DEMO_SUB_CS, DEMO_SUB_JTI, DEMO_SUB_MID,
};

pub fn run_clients(endpoint: &str, demo: &DemoConfig) -> Result<(), String> {
    let client = ClientConfig::from_env_and_cli(true, None)?;
    let sub_ticket = issue_ticket(
        DEMO_SUB_MID,
        DEMO_SUB_CS,
        TicketRole::Sub,
        &demo.room_id,
        SCHEMA_TAG,
        DEMO_SUB_JTI,
    )?;
    let pub_ticket = issue_ticket(
        DEMO_PUB_MID,
        DEMO_PUB_CS,
        TicketRole::Pub,
        &demo.room_id,
        SCHEMA_TAG,
        DEMO_PUB_JTI,
    )?;

    let mut subscriber = LiveSession::open(&session_target(
        endpoint,
        sub_ticket,
        ClientKind::Viewer,
        &client,
        &demo.room_id,
    ))
    .map_err(|err| format!("subscriber: {err}"))?;
    println!("subscriber hello ok slot={}", subscriber.state.slot.raw());

    let mut publisher = LiveSession::open(&session_target(
        endpoint,
        pub_ticket,
        ClientKind::Publisher,
        &client,
        &demo.room_id,
    ))
    .map_err(|err| format!("publisher: {err}"))?;
    println!("publisher hello ok slot={}", publisher.state.slot.raw());

    let mut source = MockTelemetrySource::new();
    let payload = publisher
        .publish(&mut source)
        .map_err(|err| format!("publish: {err}"))?;
    println!("publisher sent {} bytes", payload.len());

    subscriber
        .wait_for_payload(&payload)
        .map_err(|err| format!("subscribe: {err}"))?;
    println!("subscriber received broadcast");

    publisher
        .close()
        .map_err(|err| format!("publisher close: {err}"))?;
    subscriber
        .close()
        .map_err(|err| format!("subscriber close: {err}"))?;
    Ok(())
}
