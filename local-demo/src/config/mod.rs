//! Local demo configuration and default table.

mod defaults;
mod demo;

pub use defaults::{
    DEMO_PUB_CS, DEMO_PUB_JTI, DEMO_PUB_MID, DEMO_READY_WAIT_MS, DEMO_SUB_CS, DEMO_SUB_JTI,
    DEMO_SUB_MID, DEMO_TICKET_SECRET,
};
pub use demo::DemoConfig;
