//! Collector trait for a local or mock telemetry source.

mod collector;
mod error;
mod frame;

pub use collector::Collector;
pub use error::CollectError;
pub use frame::RawFrame;
