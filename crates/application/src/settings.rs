use limits_domain::{
    Account, AccountId, AlertKind, AlertMemory, HeadlineRule, Thresholds, UsageSnapshot,
};

#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub enum Language {
    /// Follow the operating system.
    #[default]
    System,
    En,
    Ru,
}

/// What the menu bar / tray shows.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub enum TrayMode {
    /// An entry per account (one tray icon each on Windows and Linux).
    #[default]
    PerAccount,
    /// One entry for all accounts: the tightest of them.
    Combined,
}

/// The look of the panel and the settings window.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub enum Theme {
    /// Minimal rows on the system's glass material.
    #[default]
    Glass,
    /// The first look: a quiet card with thin bars.
    Classic,
    /// The encoder deck.
    Encoder,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct NotificationPrefs {
    pub enabled: bool,
    pub warning: bool,
    pub critical: bool,
    pub restored: bool,
}

impl Default for NotificationPrefs {
    fn default() -> Self {
        Self {
            enabled: true,
            warning: true,
            critical: true,
            restored: true,
        }
    }
}

impl NotificationPrefs {
    pub fn allows(&self, kind: AlertKind) -> bool {
        self.enabled
            && match kind {
                AlertKind::Warning => self.warning,
                AlertKind::Critical => self.critical,
                AlertKind::Restored => self.restored,
            }
    }
}

#[derive(Debug, Clone, PartialEq, Default)]
pub struct Settings {
    pub language: Language,
    pub thresholds: Thresholds,
    pub notifications: NotificationPrefs,
    pub tray_mode: TrayMode,
    pub headline: HeadlineRule,
    pub theme: Theme,
    pub launch_at_login: bool,
    pub onboarding_completed: bool,
}

/// What the person set up: persisted as is.
#[derive(Debug, Clone, PartialEq, Default)]
pub struct AppConfig {
    pub accounts: Vec<Account>,
    pub settings: Settings,
}

/// What the app learned: last numbers per account and the alert memory. Losing it costs
/// only a refresh, so a broken cache is replaced, never reported.
#[derive(Debug, Clone, PartialEq, Default)]
pub struct CacheData {
    pub snapshots: Vec<(AccountId, UsageSnapshot)>,
    pub alerts: AlertMemory,
}
