//! Domain-agnostic client pipeline.
//!
//! Collectors, normalizers, filters, and the transport pipeline are traits
//! plus envelope helpers. Game-specific implementations live in `adapters/*`.
//!
//! Internal layout:
//! - `collect`: source collector trait
//! - `normalize`: decoded-frame normalizer trait
//! - `filter`: outbound payload filter trait
//! - `transport`: uplink pipeline contract and envelope helpers

#![forbid(unsafe_code)]

pub mod collect;
pub mod filter;
pub mod normalize;
pub mod transport;

pub use collect::{CollectError, Collector, RawFrame};
pub use filter::Filter;
pub use normalize::Normalizer;
pub use transport::{
    client_kind_for_publisher, decode_frame, encode_hello, encode_summary, Pipeline, PipelineError,
};
