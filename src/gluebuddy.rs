//! GlueBuddy daemon core: registry of conditions + run/report.

use std::sync::Arc;

use crate::condition::{CheckResult, Condition, Severity};
use crate::state::BuddyState;
use crate::GluebuddyError;

/// Report for one watcher run.
#[derive(Debug)]
pub struct WatcherReport {
    /// Condition name.
    pub name: String,
    /// Result.
    pub result: CheckResult,
}

/// The gluebuddy daemon: a registry of [`Condition`] watchers.
pub struct GlueBuddy {
    conditions: Vec<Arc<dyn Condition>>,
    state: BuddyState,
}

impl GlueBuddy {
    /// Empty buddy.
    pub fn new() -> Self {
        Self {
            conditions: Vec::new(),
            state: BuddyState::default(),
        }
    }

    /// Register a condition watcher.
    pub fn register(&mut self, condition: Arc<dyn Condition>) {
        self.conditions.push(condition);
    }

    /// Number of registered conditions.
    pub fn len(&self) -> usize {
        self.conditions.len()
    }

    /// Whether no conditions are registered.
    pub fn is_empty(&self) -> bool {
        self.conditions.is_empty()
    }

    /// Read-only state access.
    pub fn state(&self) -> &BuddyState {
        &self.state
    }

    /// Mutable state access (for tests/persistence).
    pub fn state_mut(&mut self) -> &mut BuddyState {
        &mut self.state
    }

    /// Run all conditions, recording results in state.
    ///
    /// `now` is the unix timestamp recorded for each check.
    pub fn run_all(&mut self, now: i64) -> Vec<WatcherReport> {
        let mut reports = Vec::new();
        for cond in &self.conditions {
            let name = cond.name().to_string();
            let result = cond.check().unwrap_or_else(|e| {
                CheckResult::fail(Severity::Critical, format!("watcher error: {e}"))
            });
            self.state.record(&name, result.ok, now);
            reports.push(WatcherReport { name, result });
        }
        reports
    }

    /// Run all conditions and summarize failures by severity.
    pub fn run_and_summarize(&mut self, now: i64) -> (usize, usize, usize) {
        let reports = self.run_all(now);
        let mut ok = 0;
        let mut warn = 0;
        let mut crit = 0;
        for r in &reports {
            if r.result.ok {
                ok += 1;
            } else {
                match r.result.severity {
                    Severity::Warning => warn += 1,
                    Severity::Critical => crit += 1,
                    Severity::Info => {}
                }
            }
        }
        (ok, warn, crit)
    }
}

impl Default for GlueBuddy {
    fn default() -> Self {
        Self::new()
    }
}

/// Example condition used in tests: always passes.
pub struct AlwaysOk;
impl Condition for AlwaysOk {
    fn name(&self) -> &str {
        "test:always-ok"
    }
    fn description(&self) -> &str {
        "test condition"
    }
    fn check(&self) -> Result<CheckResult, GluebuddyError> {
        Ok(CheckResult::pass("fine"))
    }
}

/// Example condition: always fails critically.
pub struct AlwaysFail;
impl Condition for AlwaysFail {
    fn name(&self) -> &str {
        "test:always-fail"
    }
    fn description(&self) -> &str {
        "failing test condition"
    }
    fn check(&self) -> Result<CheckResult, GluebuddyError> {
        Ok(CheckResult::fail(Severity::Critical, "broken"))
    }
}
