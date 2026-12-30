//! Infrastructure of agent-limits: adapters for the application's ports.
//!
//! - [`codex`], [`claude`], [`antigravity`]: read limits through each provider's own CLI;
//!   no auth tokens are touched and no model is called.
//! - [`process`]: child processes with timeouts, killed with their process group.
//! - [`tools`]: finding the CLIs (GUI apps on macOS do not inherit the shell's PATH).
//! - [`storage`]: config and cache as JSON files, written atomically.
//! - [`discovery`], [`provision`], [`sign_in`]: onboarding and adding accounts.

pub mod antigravity;
pub mod claude;
pub mod clock;
pub mod codex;
pub mod discovery;
mod json;
pub mod process;
pub mod provision;
pub mod sign_in;
pub mod storage;
pub mod tools;

pub use antigravity::AntigravityReader;
pub use claude::ClaudeReader;
pub use clock::SystemClock;
pub use codex::CodexReader;
pub use discovery::CliDiscovery;
pub use provision::HomeProvisioner;
pub use sign_in::CliSignIn;
pub use storage::{JsonCacheStore, JsonConfigStore};
pub use tools::Toolbox;
