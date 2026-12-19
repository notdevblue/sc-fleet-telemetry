//! Agent-only normalization interfaces.
//!
//! Presence detection, summary projection, and share-profile filtering run on
//! the member PC. The relay never imports this crate.

#![forbid(unsafe_code)]

pub mod filter;
pub mod presence;
pub mod summary;

pub use filter::{ShareGroup, ShareProfile, ShareProfileFilter};
pub use presence::{FieldPresence, PresenceDetector, PresenceMap};
pub use summary::{SummaryProjection, SummaryProjector};

/// Marker that this crate is compiled only into the local agent.
pub const AGENT_ONLY: bool = true;
