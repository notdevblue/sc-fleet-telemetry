//! Source collector traits and collected frame types.

mod collector;
mod error;
mod frame;
mod source;
mod uplink;

pub use collector::Collector;
pub use error::CollectError;
pub use frame::RawFrame;
pub use source::TelemetrySource;
pub use uplink::UplinkSample;
