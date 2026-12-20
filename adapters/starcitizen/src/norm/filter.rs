//! Share-profile filter applied on the client before uplink.

/// Field groups controlled by the share profile.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum ShareGroup {
    Link,
    Location,
    SeatRole,
    Ship,
    ShieldHull,
    Alerts,
    Quantum,
    FuelPower,
    Vitals,
    DownedDeath,
    Auec,
    TrackedContracts,
    CrimeStat,
    Intoxication,
    DebugInfo,
    ShardName,
    ForceFeedback,
}

/// Default share profile from the public architecture.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ShareProfile {
    pub share_debug: bool,
    pub share_shard_name: bool,
}

impl Default for ShareProfile {
    fn default() -> Self {
        Self {
            share_debug: false,
            share_shard_name: false,
        }
    }
}

impl ShareProfile {
    pub fn is_shared_by_default(group: ShareGroup) -> bool {
        matches!(
            group,
            ShareGroup::Link
                | ShareGroup::Location
                | ShareGroup::SeatRole
                | ShareGroup::Ship
                | ShareGroup::ShieldHull
                | ShareGroup::Alerts
                | ShareGroup::Quantum
                | ShareGroup::FuelPower
                | ShareGroup::Vitals
                | ShareGroup::DownedDeath
        )
    }

    pub fn allows(&self, group: ShareGroup) -> bool {
        match group {
            ShareGroup::ForceFeedback => false,
            ShareGroup::DebugInfo => self.share_debug,
            ShareGroup::ShardName => self.share_shard_name || self.share_debug,
            other => Self::is_shared_by_default(other),
        }
    }
}

/// Removes fields the local share profile does not allow.
pub trait ShareProfileFilter {
    type Payload;

    fn apply(&self, payload: &mut Self::Payload, profile: &ShareProfile);
}
