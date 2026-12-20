//! Domain-agnostic client pipeline.
//!
//! Collectors, normalizers, filters, and the transport pipeline are traits
//! only. Game-specific implementations live in `adapters/*`. Failures use
//! `shared-error`.
//!
//! Internal layout:
//! - `collect`: source collector trait
//! - `normalize`: decoded-frame normalizer trait
//! - `filter`: outbound payload filter trait
//! - `transport`: uplink pipeline contract

#![forbid(unsafe_code)]

pub mod collect;
pub mod filter;
pub mod normalize;
pub mod transport;

pub use collect::{Collector, RawFrame};
pub use filter::Filter;
pub use normalize::Normalizer;
pub use transport::Pipeline;
