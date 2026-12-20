//! Shared listener state: engine, ticket verifier, replay window, connections.

use std::collections::HashSet;
use std::sync::mpsc::Sender;
use std::sync::{Mutex, MutexGuard};
use std::time::Duration;

use server_core::RoomEngine;
use shared_auth::HmacTicketVerifier;
use shared_types::{RoomId, SlotId};

use super::error::ListenError;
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
    pub fn from_config(config: &ServerConfig) -> Result<Self, ListenError> {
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

    pub fn lock_engine(&self) -> Result<MutexGuard<'_, RoomEngine>, ListenError> {
        self.engine.lock().map_err(|_| ListenError::EngineLock)
    }

    pub fn lock_connections(&self) -> Result<MutexGuard<'_, Vec<ConnHandle>>, ListenError> {
        self.connections.lock().map_err(|_| ListenError::ConnLock)
    }

    pub fn next_id(&self) -> Result<u64, ListenError> {
        let mut next = self
            .next_conn_id
            .lock()
            .map_err(|_| ListenError::ConnIdLock)?;
        let id = *next;
        *next = next.saturating_add(1);
        Ok(id)
    }

    pub fn remember_jti(&self, jti: String) -> Result<(), ListenError> {
        let mut used = self.used_jti.lock().map_err(|_| ListenError::JtiLock)?;
        if !used.insert(jti) {
            return Err(ListenError::JtiAlreadyUsed);
        }
        Ok(())
    }
}
