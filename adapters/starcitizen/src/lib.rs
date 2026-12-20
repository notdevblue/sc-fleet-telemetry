//! Star Citizen 5.0 adapter over the client foundation.
//!
//! Schema tag, protobuf package, official local endpoint, SDK proto
//! paths, collection, and SC-specific normalization live only in this crate.
//! Server crates must not depend on it.
//!
//! Internal layout:
//! - `schema`: tag, package, local endpoint, SDK proto paths
//! - `collect`: SC collector implementing `client-core`
//! - `norm`: presence, share-profile filter, summary, events

#![forbid(unsafe_code)]

pub mod collect;
pub mod norm;
pub mod schema;

pub use collect::StarCitizenCollector;
pub use norm::{
    DomainEvent, DomainFrame, EmptyPresenceMap, EventExtractor, EventKind, FieldPresence, GameLink,
    PresenceDetector, PresenceMap, ShareGroup, ShareProfile, ShareProfileFilter, SummaryProjection,
    SummaryProjector, MVP_SUMMARY_GROUPS,
};
pub use schema::{
    SchemaPin, API_PROTO, DEFAULT_GRPC_ENDPOINT, DEFAULT_STREAM_HZ, GAME_VERSION, PROTO_PACKAGE,
    PROTO_ROOT, SCHEMA_TAG, SDK_ROOT, TYPES_PROTO,
};

/// Marker that this adapter is compiled only into the local client runtime.
pub const CLIENT_ONLY: bool = true;
