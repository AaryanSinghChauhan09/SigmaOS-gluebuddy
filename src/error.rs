//! Error types for the gluebuddy component.

/// Errors that can occur in gluebuddy watchers.
#[derive(Debug, thiserror::Error)]
pub enum GluebuddyError {
    /// A watcher failed to run its check.
    #[error("watcher error: {0}")]
    Watcher(String),

    /// I/O error persisting state.
    #[error("io error: {0}")]
    Io(#[from] std::io::Error),
}
