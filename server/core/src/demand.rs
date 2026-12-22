//! On-demand detail refcounts. Publishers send detail only while demand > 0.

use std::collections::HashMap;

use shared_types::SlotId;

/// Viewer demand for drill-down detail, keyed by target slot.
#[derive(Debug, Default, Clone)]
pub struct DemandTable {
    counts: HashMap<u32, u32>,
}

impl DemandTable {
    pub fn subscribe(&mut self, slot: SlotId) -> bool {
        let entry = self.counts.entry(slot.raw()).or_insert(0);
        *entry = entry.saturating_add(1);
        *entry == 1
    }

    pub fn unsubscribe(&mut self, slot: SlotId) -> bool {
        match self.counts.get_mut(&slot.raw()) {
            Some(count) if *count > 1 => {
                *count -= 1;
                false
            }
            Some(_) => {
                self.counts.remove(&slot.raw());
                true
            }
            None => false,
        }
    }

    pub fn demanded(&self, slot: SlotId) -> bool {
        self.counts.get(&slot.raw()).copied().unwrap_or(0) > 0
    }
}
