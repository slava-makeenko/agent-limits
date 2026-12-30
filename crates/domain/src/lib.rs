//! Domain layer of agent-limits.
//!
//! Pure entities and rules: which accounts exist, what a usage window is, how much of it
//! is left, which level that is, and when a person should be told about it. Nothing here
//! performs I/O or knows about CLIs, files or the UI.

mod account;
mod alerts;
mod level;
mod provider;
mod time;
mod usage;

pub use account::{Account, AccountId, InvalidAccountId, MAX_LABEL_CHARS, normalize_label};
pub use alerts::{Alert, AlertKind, AlertMemory, WindowMemory};
pub use level::{InvalidThresholds, Level, Thresholds};
pub use provider::ProviderKind;
pub use time::Timestamp;
pub use usage::{
    AccountIdentity, AccountUsage, FIVE_HOURS, HeadlineRule, SnapshotSource, UsageError, UsageSnapshot,
    UsageWindow, WEEK,
};
