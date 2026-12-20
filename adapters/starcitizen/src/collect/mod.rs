//! Star Citizen collection: live/mock collector and synthetic source.

mod collector;
mod mock;
mod payload;

pub use collector::StarCitizenCollector;
pub use mock::MockTelemetrySource;
