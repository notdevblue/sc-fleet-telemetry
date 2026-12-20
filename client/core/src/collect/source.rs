//! Domain-neutral telemetry source implemented by collect adapters.

use super::error::CollectError;
use super::uplink::UplinkSample;

/// Yields the next uplink sample. Game adapters implement this trait.
pub trait TelemetrySource {
    fn next_sample(&mut self) -> Result<UplinkSample, CollectError>;
}
