//! Star Citizen 5.0 adapter over the client foundation.
//!
//! Schema tag, protobuf package, official local endpoint, vendored proto
//! paths, collection, and SC-specific normalization live only in this crate.
//! Server crates must not depend on it.
//!
//! Internal layout:
//! - `schema`: tag, package, local endpoint, vendored proto paths
//! - `collect`: SC collector implementing `client-core`
//! - `norm`: presence, share-profile filter, summary, events

#![forbid(unsafe_code)]

pub mod collect;
pub mod norm;
pub mod schema;

pub use collect::StarCitizenCollector;
pub use norm::event::{DomainEvent, EventExtractor, EventKind};
pub use norm::filter::{ShareGroup, ShareProfile, ShareProfileFilter};
pub use norm::model::{DomainFrame, GameLink};
pub use norm::presence::{EmptyPresenceMap, FieldPresence, PresenceDetector, PresenceMap};
pub use norm::summary::{SummaryProjection, SummaryProjector, MVP_SUMMARY_GROUPS};
pub use schema::identity::{SchemaPin, GAME_VERSION, PROTO_PACKAGE, SCHEMA_TAG};
pub use schema::local::{DEFAULT_GRPC_ENDPOINT, DEFAULT_STREAM_HZ};
pub use schema::source::{API_PROTO, TYPES_PROTO, VENDORED_PROTO_ROOT};

/// Marker that this adapter is compiled only into the local client runtime.
pub const CLIENT_ONLY: bool = true;
