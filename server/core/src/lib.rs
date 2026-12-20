//! Domain-agnostic server engine.
//!
//! Shared identifiers and presence come from `shared-types`. Failures use
//! `shared-error`. This crate owns room membership, delivery target selection,
//! subscription demand, lifecycle, and engine session state used only by the
//! server runtime.
//!
//! Internal layout:
//! - `membership`: rooms, slots, snapshots
//! - `delivery`: broadcast target selection
//! - `routing`: tick fan-out and backpressure
//! - `demand`: drill-down refcounts
//! - `lifecycle`: stale / disconnect state
//! - `engine`: limits and in-memory session state

#![forbid(unsafe_code)]

pub mod delivery;
pub mod demand;
pub mod engine;
pub mod lifecycle;
pub mod membership;
pub mod routing;

pub use delivery::room_targets;
pub use demand::DemandTable;
pub use engine::{EngineLimits, RoomEngine, ServerEngine};
pub use lifecycle::{StalePolicy, StaleTransition};
pub use membership::{MemberSlot, Room, RoomSnapshot, SlotSnapshot};
pub use routing::{BackpressureAction, FanoutPlan, SendQueue};
pub use shared_types::{PresenceState, RoomId, SlotId};
