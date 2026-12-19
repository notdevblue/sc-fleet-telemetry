//! Shared identifiers and status types used by server and client foundations.
//!
//! This crate depends only on the standard library. Protocol framing, ticket
//! claims, and game-specific models live in other crates.
//!
//! Internal layout:
//! - `identity`: RoomId, SlotId
//! - `presence`: slot presence state

#![forbid(unsafe_code)]

pub mod identity;
pub mod presence;

pub use identity::{RoomId, SlotId};
pub use presence::PresenceState;
