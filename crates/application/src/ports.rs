//! Ports: what the application needs from the outside world. Adapters implement them in
//! the infrastructure crate (CLIs, files) and in the Tauri shell (notifications, events).

use std::fmt;
use std::path::PathBuf;

use async_trait::async_trait;
use limits_domain::{
    Account, AccountId, Alert, ProviderKind, Timestamp, UsageError, UsageSnapshot,
};

use crate::{AppConfig, CacheData};

/// Reads one provider's limits. One implementation per [`ProviderKind`].
#[async_trait]
pub trait UsageReader: Send + Sync {
    /// Current limits of `account`. With `with_identity` it also says who is signed in
    /// (costs another CLI call for some providers, so it is asked for rarely).
    async fn read(
        &self,
        account: &Account,
        with_identity: bool,
    ) -> Result<UsageSnapshot, UsageError>;
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct StoreError(pub String);

impl fmt::Display for StoreError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str(&self.0)
    }
}

impl std::error::Error for StoreError {}

/// Accounts and settings.
pub trait ConfigStore: Send + Sync {
    /// `Ok(None)` on the first run.
    fn load(&self) -> Result<Option<AppConfig>, StoreError>;
    fn save(&self, config: &AppConfig) -> Result<(), StoreError>;
}

/// Last numbers and alert memory. Missing or unreadable → empty.
pub trait CacheStore: Send + Sync {
    fn load(&self) -> CacheData;
    fn save(&self, cache: &CacheData) -> Result<(), StoreError>;
}

pub trait Clock: Send + Sync {
    fn now(&self) -> Timestamp;
}

/// Tells the person about an alert (system notification).
pub trait Notifier: Send + Sync {
    fn notify(&self, alert: &Alert, account: &Account);
}

/// Something the UI shows has changed.
pub trait ChangeListener: Send + Sync {
    fn changed(&self);
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ProviderAvailability {
    pub kind: ProviderKind,
    pub installed: bool,
    pub path: Option<PathBuf>,
}

/// A sign-in found on this computer.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct DiscoveredAccount {
    pub kind: ProviderKind,
    /// `None` = the CLI's default folder.
    pub home: Option<PathBuf>,
    pub suggested_label: Option<String>,
    pub signed_in: bool,
    pub email: Option<String>,
    /// Filled in by the service: the account is already watched.
    pub already_added: bool,
}

#[derive(Debug, Clone, PartialEq, Eq, Default)]
pub struct Discovery {
    pub providers: Vec<ProviderAvailability>,
    pub accounts: Vec<DiscoveredAccount>,
}

/// Finds installed CLIs and the sign-ins they already have.
#[async_trait]
pub trait AccountDiscovery: Send + Sync {
    async fn discover(&self) -> Discovery;
}

/// Creates the private config folder a new sign-in lives in.
pub trait AccountProvisioner: Send + Sync {
    fn provision(&self, kind: ProviderKind, id: &AccountId) -> Result<PathBuf, StoreError>;
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum SignInProgress {
    /// The sign-in page, in case the browser did not open by itself.
    Url(String),
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum SignInError {
    NotInstalled,
    Cancelled,
    Failed(String),
}

impl fmt::Display for SignInError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::NotInstalled => f.write_str("CLI not installed"),
            Self::Cancelled => f.write_str("cancelled"),
            Self::Failed(reason) => f.write_str(reason),
        }
    }
}

impl std::error::Error for SignInError {}

/// Runs a CLI's own browser sign-in for an account. Dropping the future cancels it.
#[async_trait]
pub trait SignInGateway: Send + Sync {
    async fn sign_in(
        &self,
        account: &Account,
        progress: &(dyn Fn(SignInProgress) + Send + Sync),
    ) -> Result<(), SignInError>;
}
