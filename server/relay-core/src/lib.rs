//! Server-only relay engine skeleton.
//!
//! Shared identifiers, presence, demand messages, and payload ceilings come
//! from `relay-wire`. This crate owns room membership, fan-out, demand
//! refcounts, and stale tracking used only by the relay server.
//!
//! Internal layout:
//! - `membership`: rooms, slots, snapshots
//! - `delivery`: tick fan-out and backpressure
//! - `demand`: drill-down refcounts
//! - `lifecycle`: stale / disconnect state
//! - `engine`: limits and the engine contract

#![forbid(unsafe_code)]

pub mod delivery;
pub mod demand;
pub mod engine;
pub mod lifecycle;
pub mod membership;

pub use delivery::{BackpressureAction, FanoutPlan, SendQueue};
pub use demand::DemandTable;
pub use engine::{EngineError, EngineLimits, RelayEngine, SkeletonEngine};
pub use lifecycle::{StalePolicy, StaleTransition};
pub use membership::{MemberSlot, Room, RoomSnapshot, SlotSnapshot};
pub use relay_wire::{PresenceState, RoomId, SlotId};
