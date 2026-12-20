//! Shared listener state: engine, ticket verifier, replay window, connections.

use std::collections::HashSet;
use std::sync::mpsc::Sender;
use std::sync::Mutex;
use std::time::Duration;

use server_core::RoomEngine;
use shared_auth::HmacTicketVerifier;
use shared_error::{Error, Result};
use shared_types::{RoomId, SlotId};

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
