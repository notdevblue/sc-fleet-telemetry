//! Tick routing, fan-out planning, and per-connection backpressure.

mod backpressure;
mod fanout;

pub use backpressure::{BackpressureAction, SendQueue};
pub use fanout::FanoutPlan;
