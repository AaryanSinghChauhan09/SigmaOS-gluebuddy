//! Integration tests for sigmaos-gluebuddy.

use std::sync::Arc;

use gluebuddy::{AlwaysFail, AlwaysOk, CheckResult, Condition, GlueBuddy, Severity};

struct Failing;
impl Condition for Failing {
    fn name(&self) -> &str {
        "custom:fail"
    }
    fn description(&self) -> &str {
        "custom failing"
    }
    fn check(&self) -> Result<CheckResult, gluebuddy::GluebuddyError> {
        Ok(CheckResult::fail(Severity::Warning, "warn detail"))
    }
}

#[test]
fn test_register_and_run() {
    let mut buddy = GlueBuddy::new();
    buddy.register(Arc::new(AlwaysOk));
    buddy.register(Arc::new(AlwaysFail));
    assert_eq!(buddy.len(), 2);
    let (ok, warn, crit) = buddy.run_and_summarize(1700000000);
    assert_eq!(ok, 1);
    assert_eq!(crit, 1);
    assert_eq!(warn, 0);
}

#[test]
fn test_failure_counts_tracked() {
    let mut buddy = GlueBuddy::new();
    buddy.register(Arc::new(AlwaysFail));
    buddy.run_all(100);
    buddy.run_all(200);
    assert_eq!(buddy.state().failures("test:always-fail"), 2);
}

#[test]
fn test_empty_buddy() {
    let buddy = GlueBuddy::new();
    assert!(buddy.is_empty());
}
