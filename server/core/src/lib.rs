//! Domain-agnostic server engine skeleton.
//!
//! Shared identifiers and presence come from `shared-types`. This crate owns
//! room membership, routing, subscription demand, and lifecycle used only by
//! the server runtime.
//!
//! Internal layout:
//! - `membership`: rooms, slots, snapshots
//! - `routing`: tick fan-out and backpressure
//! - `demand`: drill-down refcounts
//! - `lifecycle`: stale / disconnect state
//! - `engine`: limits and the engine contract

#![forbid(unsafe_code)]

pub mod demand;
pub mod engine;
pub mod lifecycle;
pub mod membership;
pub mod routing;

pub use demand::DemandTable;
pub use engine::{EngineError, EngineLimits, ServerEngine, SkeletonEngine};
pub use lifecycle::{StalePolicy, StaleTransition};
pub use membership::{MemberSlot, Room, RoomSnapshot, SlotSnapshot};
pub use routing::{BackpressureAction, FanoutPlan, SendQueue};
pub use shared_types::{PresenceState, RoomId, SlotId};
