//! Star Citizen schema pin, SDK proto paths, and local service facts.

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

/// Official SDK submodule root relative to the workspace.
pub const SDK_ROOT: &str = "third_party/starcitizen-sdk";

/// Official proto root inside the pinned SDK submodule.
pub const PROTO_ROOT: &str = "third_party/starcitizen-sdk/crates/sc-telemetry-proto/proto";

/// Relative paths of the official schema files in the pinned SDK submodule.
pub const API_PROTO: &str =
    "third_party/starcitizen-sdk/crates/sc-telemetry-proto/proto/sc/game/telemetry/v1/api.proto";
pub const TYPES_PROTO: &str =
    "third_party/starcitizen-sdk/crates/sc-telemetry-proto/proto/sc/game/telemetry/v1/types.proto";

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
