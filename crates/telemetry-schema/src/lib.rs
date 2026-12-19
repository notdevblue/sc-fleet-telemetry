//! Pinned Star Citizen Alpha 5.0.4 telemetry schema skeleton.
//!
//! Official `.proto` files from `cig-oss/starcitizen-sdk` tag `sc-5.0.4` are
//! vendored at `proto/sc-5.0.4/`. Code generation is deferred; this crate
//! currently exposes the pin metadata the agent will compile against.
//!
//! The live relay must not depend on this crate.

#![forbid(unsafe_code)]

/// SDK / schema pin used by Hello and tickets.
pub const SCHEMA_TAG: &str = "sc-5.0.4";

/// Protobuf package name for this pin.
pub const PROTO_PACKAGE: &str = "sc.game.telemetry.v1";

/// Game version named by the official SDK tag.
pub const GAME_VERSION: &str = "Star Citizen Alpha 5.0.0";

/// Default local gRPC endpoint published by the official telemetry service.
pub const DEFAULT_GRPC_ENDPOINT: &str = "127.0.0.1:2942";

/// Default stream rate advertised by the official schema comments.
pub const DEFAULT_STREAM_HZ: u32 = 20;

/// Vendored proto root relative to the workspace.
pub const VENDORED_PROTO_ROOT: &str = "proto/sc-5.0.4";

/// Relative paths of the vendored schema files.
pub const API_PROTO: &str = "proto/sc-5.0.4/sc/game/telemetry/v1/api.proto";
pub const TYPES_PROTO: &str = "proto/sc-5.0.4/sc/game/telemetry/v1/types.proto";

/// Placeholder until prost/tonic generation is wired in a later phase.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct SchemaPin {
    pub tag: &'static str,
    pub package: &'static str,
}

impl SchemaPin {
    pub const SC_5_0_4: Self = Self {
        tag: SCHEMA_TAG,
        package: PROTO_PACKAGE,
    };
}

impl Default for SchemaPin {
    fn default() -> Self {
        Self::SC_5_0_4
    }
}
