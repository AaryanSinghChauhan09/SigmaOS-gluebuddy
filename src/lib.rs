//! SigmaOS gluebuddy component.
//!
//! Rust implementation of `archlinux/gluebuddy`: a daemon that watches
//! aspects of the Arch Linux infrastructure and verifies conditions hold
//! (GitLab pipelines, Keycloak realms, mirror sync, etc.).
//!
//! Ported core: the component registry + condition-check model — each
//! watcher is a `Condition` returning a status; `GlueBuddy` runs them and
//! produces a report. HTTP-backed watchers (gitlab/keycloak upstream
//! modules) use a trait so they can be tested without network.

#![forbid(unsafe_code)]
#![warn(missing_docs)]

pub mod condition;
pub mod error;
pub mod gluebuddy;
pub mod state;

pub use condition::{CheckResult, Condition, Severity};
pub use error::GluebuddyError;
pub use gluebuddy::{AlwaysFail, AlwaysOk, GlueBuddy, WatcherReport};
pub use state::BuddyState;
