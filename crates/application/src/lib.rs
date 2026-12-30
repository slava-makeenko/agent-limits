//! Application layer of agent-limits: what the app does, independent of how.
//!
//! [`LimitsService`] is the single entry point for the presentation layer. It talks to the
//! outside world only through the ports in [`ports`]; adapters live in the infrastructure
//! crate and are wired together in the Tauri shell.

mod policy;
pub mod ports;
mod service;
mod settings;

pub use policy::{RefreshMode, RefreshPolicy};
pub use service::{AccountEntry, AccountPatch, Deps, ImportRequest, LimitsService, ServiceError};
pub use settings::{AppConfig, CacheData, Language, NotificationPrefs, Settings, Theme, TrayMode};
