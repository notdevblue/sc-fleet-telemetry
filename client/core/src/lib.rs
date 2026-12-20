//! Domain-agnostic client pipeline and session contracts.
//!
//! Collectors, sources, sinks, normalizers, filters, and frame conversion
//! are traits and helpers only. Game-specific implementations live in
//! `adapters/*`. WebSocket I/O lives in `client-runtime`.
//!
//! Internal layout:
//! - `collect`: source collector and telemetry source traits
//! - `normalize`: decoded-frame normalizer trait
//! - `filter`: outbound payload filter trait
//! - `transport`: uplink pipeline contract
//! - `sink`: downlink receive and subscribe sink
//! - `convert`: Hello and uplink envelope conversion
//! - `session`: session phase and counters

#![forbid(unsafe_code)]

pub mod collect;
pub mod convert;
pub mod filter;
pub mod normalize;
pub mod session;
pub mod sink;
pub mod transport;

pub use collect::{CollectError, Collector, RawFrame, TelemetrySource, UplinkSample};
pub use convert::{decode_frame, hello_bytes, uplink_bytes, ConvertError};
pub use filter::Filter;
pub use normalize::Normalizer;
pub use session::{SessionPhase, SessionState};
pub use sink::{FrameSink, SinkError};
pub use transport::{Pipeline, PipelineError};
