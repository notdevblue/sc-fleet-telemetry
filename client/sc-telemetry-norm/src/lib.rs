//! Star Citizen 5.0 domain normalization.
//!
//! Presence, share-profile filtering, summary projection, and event extraction
//! run on the member PC. The relay never imports this crate. This crate does
//! not depend on server crates or on transport / OS infrastructure.
//!
//! Internal layout:
//! - `model`: domain frame / event types
//! - `presence`: proto3 presence detection
//! - `filter`: share-profile rules
//! - `summary`: situation-board projection
//! - `event`: discrete event extraction

#![forbid(unsafe_code)]

pub mod event;
pub mod filter;
pub mod model;
pub mod presence;
pub mod summary;

pub use event::{DomainEvent, EventExtractor, EventKind};
pub use filter::{ShareGroup, ShareProfile, ShareProfileFilter};
pub use model::{DomainFrame, GameLink};
pub use presence::{EmptyPresenceMap, FieldPresence, PresenceDetector, PresenceMap};
pub use summary::{SummaryProjection, SummaryProjector, MVP_SUMMARY_GROUPS};

/// Marker that this crate is compiled only into the local agent.
pub const AGENT_ONLY: bool = true;
