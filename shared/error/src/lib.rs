//! Domain-agnostic error type shared by every workspace crate.
//!
//! This crate depends only on the standard library. Protocol framing, ticket
//! claims, and runtime wiring map their failures onto [`Error`] and [`ErrorKind`].
//!
//! Internal layout:
//! - `kind`: practical failure classification
//! - `error`: [`Error`], constructors, and [`Result`]

#![forbid(unsafe_code)]

mod error;
mod kind;

pub use error::{Error, Result};
pub use kind::ErrorKind;
