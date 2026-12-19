//! Star Citizen Alpha 5.0.4 telemetry schema boundary.
//!
//! Schema tag, protobuf package, official local endpoint, and vendored proto
//! paths are defined only in this crate. Server crates must not depend on it.
//!
//! Internal layout:
//! - `identity`: schema tag and package pin
//! - `source`: vendored proto locations
//! - `local`: official local telemetry service facts

#![forbid(unsafe_code)]

pub mod identity;
pub mod local;
pub mod source;

pub use identity::{SchemaPin, GAME_VERSION, PROTO_PACKAGE, SCHEMA_TAG};
pub use local::{DEFAULT_GRPC_ENDPOINT, DEFAULT_STREAM_HZ};
pub use source::{API_PROTO, TYPES_PROTO, VENDORED_PROTO_ROOT};
