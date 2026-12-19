//! Official local telemetry service facts from the pinned SDK.

/// Default local gRPC endpoint published by the official telemetry service.
pub const DEFAULT_GRPC_ENDPOINT: &str = "127.0.0.1:2942";

/// Default stream rate advertised by the official schema comments.
pub const DEFAULT_STREAM_HZ: u32 = 20;
