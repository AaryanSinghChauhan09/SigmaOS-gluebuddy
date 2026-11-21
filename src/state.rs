//! Persistent state for gluebuddy (last-run timestamps, alert dedup).

use std::collections::BTreeMap;

/// State tracked between gluebuddy runs.
#[derive(Debug, Default)]
pub struct BuddyState {
    /// condition name → unix timestamp of last check.
    pub last_run: BTreeMap<String, i64>,
    /// condition name → consecutive failure count.
    pub failure_counts: BTreeMap<String, u32>,
}

impl BuddyState {
    /// Record a check outcome for a condition.
    pub fn record(&mut self, name: &str, ok: bool, now: i64) {
        self.last_run.insert(name.to_string(), now);
        if ok {
            self.failure_counts.remove(name);
        } else {
            *self.failure_counts.entry(name.to_string()).or_insert(0) += 1;
        }
    }

    /// Consecutive failures for a condition.
    pub fn failures(&self, name: &str) -> u32 {
        self.failure_counts.get(name).copied().unwrap_or(0)
    }
}
