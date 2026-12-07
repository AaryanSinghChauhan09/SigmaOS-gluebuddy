//! Condition model: each infrastructure aspect gluebuddy watches.

/// Severity of a failed condition.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Severity {
    /// Informational.
    Info,
    /// Warning — should be looked at.
    Warning,
    /// Critical — infrastructure invariant violated.
    Critical,
}

/// Outcome of a single condition check.
#[derive(Debug, Clone)]
pub struct CheckResult {
    /// Whether the condition holds.
    pub ok: bool,
    /// Human-readable detail.
    pub detail: String,
    /// Severity when `ok == false`.
    pub severity: Severity,
}

impl CheckResult {
    /// Passing result.
    pub fn pass(detail: impl Into<String>) -> Self {
        Self {
            ok: true,
            detail: detail.into(),
            severity: Severity::Info,
        }
    }
    /// Failing result with severity.
    pub fn fail(severity: Severity, detail: impl Into<String>) -> Self {
        Self {
            ok: false,
            detail: detail.into(),
            severity,
        }
    }
}

/// A named infrastructure condition gluebuddy verifies.
pub trait Condition: Send + Sync {
    /// Unique condition name (e.g. `gitlab:pipeline-status`).
    fn name(&self) -> &str;
    /// Human description.
    fn description(&self) -> &str;
    /// Run the check, returning a [`CheckResult`].
    fn check(&self) -> Result<CheckResult, crate::GluebuddyError>;
}
