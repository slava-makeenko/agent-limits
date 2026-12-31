//! Config and cache as JSON files in the app's data folder.
//!
//! The files have their own record types (with a version) so that the domain stays free of
//! serialization and the format can evolve. Writes go to a temporary file renamed over the
//! old one; on Unix the files are readable by their owner only (the cache holds emails).

use std::fs;
use std::io::Write;
use std::path::{Path, PathBuf};
use std::time::{SystemTime, UNIX_EPOCH};

use limits_application::ports::{CacheStore, ConfigStore, StoreError};
use limits_application::{
    AppConfig, CacheData, Language, NotificationPrefs, Settings, Theme, TrayMode,
};
use limits_domain::{
    Account, AccountId, AccountIdentity, AlertMemory, HeadlineRule, Level, ProviderKind,
    SnapshotSource, Thresholds, Timestamp, UsageSnapshot, UsageWindow, WindowMemory,
};
use serde::{Deserialize, Serialize};

const VERSION: u32 = 1;

// ---- Records ----

#[derive(Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
struct ConfigFile {
    version: u32,
    #[serde(default)]
    accounts: Vec<AccountRecord>,
    #[serde(default)]
    settings: SettingsRecord,
}

#[derive(Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
struct AccountRecord {
    id: String,
    kind: String,
    #[serde(default)]
    label: Option<String>,
    #[serde(default)]
    home: Option<PathBuf>,
    #[serde(default = "yes")]
    enabled: bool,
    #[serde(default = "yes")]
    in_tray: bool,
}

fn yes() -> bool {
    true
}

#[derive(Serialize, Deserialize)]
#[serde(rename_all = "camelCase", default)]
struct SettingsRecord {
    language: String,
    warning_threshold: u8,
    critical_threshold: u8,
    notifications: NotificationsRecord,
    tray_mode: String,
    headline: String,
    theme: String,
    launch_at_login: bool,
    onboarding_completed: bool,
}

#[derive(Serialize, Deserialize)]
#[serde(rename_all = "camelCase", default)]
struct NotificationsRecord {
    enabled: bool,
    warning: bool,
    critical: bool,
    restored: bool,
}

impl Default for NotificationsRecord {
    fn default() -> Self {
        let prefs = NotificationPrefs::default();
        Self {
            enabled: prefs.enabled,
            warning: prefs.warning,
            critical: prefs.critical,
            restored: prefs.restored,
        }
    }
}

impl Default for SettingsRecord {
    fn default() -> Self {
        SettingsRecord::from(&Settings::default())
    }
}

#[derive(Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
struct CacheFile {
    version: u32,
    #[serde(default)]
    snapshots: Vec<SnapshotRecord>,
    #[serde(default)]
    alerts: Vec<MemoryRecord>,
}

#[derive(Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
struct SnapshotRecord {
    account: String,
    windows: Vec<WindowRecord>,
    measured_at: i64,
    source: String,
    #[serde(default)]
    identity: Option<IdentityRecord>,
}

#[derive(Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
struct WindowRecord {
    #[serde(default)]
    group: Option<String>,
    minutes: u32,
    used_percent: f64,
    #[serde(default)]
    resets_at: Option<i64>,
}

#[derive(Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
struct IdentityRecord {
    email: Option<String>,
    plan: Option<String>,
    organization: Option<String>,
}

#[derive(Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
struct MemoryRecord {
    account: String,
    minutes: u32,
    #[serde(default)]
    group: Option<String>,
    level: String,
    remaining_percent: f64,
    #[serde(default)]
    resets_at: Option<i64>,
}

// ---- Mapping ----

fn language_slug(language: Language) -> &'static str {
    match language {
        Language::System => "system",
        Language::En => "en",
        Language::Ru => "ru",
    }
}

impl From<&Settings> for SettingsRecord {
    fn from(s: &Settings) -> Self {
        Self {
            language: language_slug(s.language).into(),
            warning_threshold: s.thresholds.warning(),
            critical_threshold: s.thresholds.critical(),
            notifications: NotificationsRecord {
                enabled: s.notifications.enabled,
                warning: s.notifications.warning,
                critical: s.notifications.critical,
                restored: s.notifications.restored,
            },
            tray_mode: match s.tray_mode {
                TrayMode::PerAccount => "perAccount",
                TrayMode::Combined => "combined",
            }
            .into(),
            headline: match s.headline {
                HeadlineRule::Tightest => "tightest",
                HeadlineRule::Short => "short",
            }
            .into(),
            theme: match s.theme {
                Theme::Glass => "glass",
                Theme::Classic => "classic",
                Theme::Encoder => "encoder",
            }
            .into(),
            launch_at_login: s.launch_at_login,
            onboarding_completed: s.onboarding_completed,
        }
    }
}

impl From<SettingsRecord> for Settings {
    fn from(r: SettingsRecord) -> Self {
        Settings {
            language: match r.language.as_str() {
                "en" => Language::En,
                "ru" => Language::Ru,
                _ => Language::System,
            },
            thresholds: Thresholds::new(r.warning_threshold, r.critical_threshold)
                .unwrap_or_default(),
            notifications: NotificationPrefs {
                enabled: r.notifications.enabled,
                warning: r.notifications.warning,
                critical: r.notifications.critical,
                restored: r.notifications.restored,
            },
            tray_mode: if r.tray_mode == "combined" {
                TrayMode::Combined
            } else {
                TrayMode::PerAccount
            },
            headline: if r.headline == "short" {
                HeadlineRule::Short
            } else {
                HeadlineRule::Tightest
            },
            // A file from before themes (or an unknown name) gets the default look.
            theme: match r.theme.as_str() {
                "classic" => Theme::Classic,
                "encoder" => Theme::Encoder,
                _ => Theme::Glass,
            },
            launch_at_login: r.launch_at_login,
            onboarding_completed: r.onboarding_completed,
        }
    }
}

fn account_from(record: AccountRecord) -> Option<Account> {
    let mut account = Account::new(
        AccountId::new(record.id).ok()?,
        ProviderKind::from_slug(&record.kind)?,
        record.home,
    );
    account.label = record.label;
    account.enabled = record.enabled;
    account.in_tray = record.in_tray;
    Some(account)
}

fn account_record(a: &Account) -> AccountRecord {
    AccountRecord {
        id: a.id.to_string(),
        kind: a.kind.slug().into(),
        label: a.label.clone(),
        home: a.home.clone(),
        enabled: a.enabled,
        in_tray: a.in_tray,
    }
}

fn snapshot_record(id: &AccountId, s: &UsageSnapshot) -> SnapshotRecord {
    SnapshotRecord {
        account: id.to_string(),
        windows: s
            .windows
            .iter()
            .map(|w| WindowRecord {
                group: w.group.clone(),
                minutes: w.minutes,
                used_percent: w.used_percent,
                resets_at: w.resets_at.map(Timestamp::as_millis),
            })
            .collect(),
        measured_at: s.measured_at.as_millis(),
        source: match s.source {
            SnapshotSource::Live => "live",
            SnapshotSource::History => "history",
        }
        .into(),
        identity: s.identity.as_ref().map(|i| IdentityRecord {
            email: i.email.clone(),
            plan: i.plan.clone(),
            organization: i.organization.clone(),
        }),
    }
}

fn snapshot_from(r: SnapshotRecord) -> Option<(AccountId, UsageSnapshot)> {
    let windows = r
        .windows
        .into_iter()
        .filter_map(|w| {
            UsageWindow::new(
                w.group,
                w.minutes,
                w.used_percent,
                w.resets_at.map(Timestamp::from_millis),
            )
        })
        .collect();
    let snapshot = UsageSnapshot {
        windows,
        measured_at: Timestamp::from_millis(r.measured_at),
        source: if r.source == "history" {
            SnapshotSource::History
        } else {
            SnapshotSource::Live
        },
        identity: r.identity.map(|i| AccountIdentity {
            email: i.email,
            plan: i.plan,
            organization: i.organization,
        }),
    };
    Some((AccountId::new(r.account).ok()?, snapshot))
}

fn level_slug(level: Level) -> &'static str {
    match level {
        Level::Normal => "normal",
        Level::Warning => "warning",
        Level::Critical => "critical",
    }
}

fn memory_from(r: MemoryRecord) -> Option<WindowMemory> {
    Some(WindowMemory {
        account: AccountId::new(r.account).ok()?,
        minutes: r.minutes,
        group: r.group,
        level: match r.level.as_str() {
            "warning" => Level::Warning,
            "critical" => Level::Critical,
            _ => Level::Normal,
        },
        remaining_percent: r.remaining_percent,
        resets_at: r.resets_at.map(Timestamp::from_millis),
    })
}

// ---- Files ----

fn write_atomically(path: &Path, bytes: &[u8]) -> Result<(), StoreError> {
    let error = |e: std::io::Error| StoreError(format!("{}: {e}", path.display()));
    if let Some(parent) = path.parent() {
        create_private_dir(parent).map_err(error)?;
    }
    let temporary = path.with_extension("json.tmp");
    let mut options = fs::OpenOptions::new();
    options.write(true).create(true).truncate(true);
    #[cfg(unix)]
    std::os::unix::fs::OpenOptionsExt::mode(&mut options, 0o600);
    let mut file = options.open(&temporary).map_err(error)?;
    file.write_all(bytes).map_err(error)?;
    file.sync_all().map_err(error)?;
    drop(file);
    fs::rename(&temporary, path).map_err(error)
}

pub(crate) fn create_private_dir(dir: &Path) -> std::io::Result<()> {
    let mut builder = fs::DirBuilder::new();
    builder.recursive(true);
    #[cfg(unix)]
    std::os::unix::fs::DirBuilderExt::mode(&mut builder, 0o700);
    builder.create(dir)
}

fn millis_now() -> u128 {
    SystemTime::now()
        .duration_since(UNIX_EPOCH)
        .map_or(0, |d| d.as_millis())
}

/// `config.json`: accounts and settings.
pub struct JsonConfigStore {
    path: PathBuf,
}

impl JsonConfigStore {
    pub fn new(dir: &Path) -> Self {
        Self {
            path: dir.join("config.json"),
        }
    }

    /// Keeps a config file this version can't use for the person (`config.<why>-<time>.json`)
    /// and starts fresh; fails if it can't be moved, so nothing overwrites it.
    fn set_aside(&self, why: &str, detail: &str) -> Result<Option<AppConfig>, StoreError> {
        let kept = self
            .path
            .with_file_name(format!("config.{why}-{}.json", millis_now()));
        log::error!("config.json {why} ({detail}); kept as {}", kept.display());
        fs::rename(&self.path, &kept)
            .map(|()| None)
            .map_err(|e| StoreError(format!("{}: {detail}; not moved: {e}", self.path.display())))
    }
}

impl ConfigStore for JsonConfigStore {
    fn load(&self) -> Result<Option<AppConfig>, StoreError> {
        let bytes = match fs::read(&self.path) {
            Ok(bytes) => bytes,
            Err(e) if e.kind() == std::io::ErrorKind::NotFound => return Ok(None),
            // Unreadable (permissions, say): moved aside like a broken file, so the first
            // save of a fresh start cannot overwrite it.
            Err(e) => return self.set_aside("unreadable", &e.to_string()),
        };
        match serde_json::from_slice::<ConfigFile>(&bytes) {
            // Written by a newer version: loading it would drop what this one doesn't know,
            // and the next save would make that loss permanent.
            Ok(file) if file.version > VERSION => {
                self.set_aside("newer", &format!("version {}", file.version))
            }
            Ok(file) => Ok(Some(AppConfig {
                accounts: file.accounts.into_iter().filter_map(account_from).collect(),
                settings: file.settings.into(),
            })),
            Err(e) => self.set_aside("broken", &e.to_string()),
        }
    }

    fn save(&self, config: &AppConfig) -> Result<(), StoreError> {
        let file = ConfigFile {
            version: VERSION,
            accounts: config.accounts.iter().map(account_record).collect(),
            settings: SettingsRecord::from(&config.settings),
        };
        let bytes = serde_json::to_vec_pretty(&file).map_err(|e| StoreError(e.to_string()))?;
        write_atomically(&self.path, &bytes)
    }
}

/// `cache.json`: last numbers and alert memory.
pub struct JsonCacheStore {
    path: PathBuf,
}

impl JsonCacheStore {
    pub fn new(dir: &Path) -> Self {
        Self {
            path: dir.join("cache.json"),
        }
    }
}

impl CacheStore for JsonCacheStore {
    fn load(&self) -> CacheData {
        let Ok(bytes) = fs::read(&self.path) else {
            return CacheData::default();
        };
        let Ok(file) = serde_json::from_slice::<CacheFile>(&bytes) else {
            log::warn!("cache.json unreadable; starting with an empty cache");
            return CacheData::default();
        };
        CacheData {
            snapshots: file
                .snapshots
                .into_iter()
                .filter_map(snapshot_from)
                .collect(),
            alerts: AlertMemory::from_entries(file.alerts.into_iter().filter_map(memory_from)),
        }
    }

    fn save(&self, cache: &CacheData) -> Result<(), StoreError> {
        let file = CacheFile {
            version: VERSION,
            snapshots: cache
                .snapshots
                .iter()
                .map(|(id, s)| snapshot_record(id, s))
                .collect(),
            alerts: cache
                .alerts
                .entries()
                .map(|m| MemoryRecord {
                    account: m.account.to_string(),
                    minutes: m.minutes,
                    group: m.group.clone(),
                    level: level_slug(m.level).into(),
                    remaining_percent: m.remaining_percent,
                    resets_at: m.resets_at.map(Timestamp::as_millis),
                })
                .collect(),
        };
        let bytes = serde_json::to_vec(&file).map_err(|e| StoreError(e.to_string()))?;
        write_atomically(&self.path, &bytes)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn temp_dir(name: &str) -> PathBuf {
        let dir = std::env::temp_dir().join(format!(
            "agent-limits-{name}-{}-{}",
            std::process::id(),
            millis_now()
        ));
        fs::create_dir_all(&dir).unwrap();
        dir
    }

    #[test]
    fn config_round_trips_and_is_private() {
        let dir = temp_dir("config");
        let store = JsonConfigStore::new(&dir);
        assert_eq!(store.load().unwrap(), None);
        let mut account = Account::new(
            AccountId::new("codex-x").unwrap(),
            ProviderKind::Codex,
            Some("/h/.codex-accounts/x".into()),
        );
        account.label = Some("Личный".into());
        account.in_tray = false;
        let config = AppConfig {
            accounts: vec![account],
            settings: Settings {
                language: Language::Ru,
                thresholds: Thresholds::new(40, 5).unwrap(),
                tray_mode: TrayMode::Combined,
                headline: HeadlineRule::Short,
                theme: Theme::Encoder,
                onboarding_completed: true,
                ..Settings::default()
            },
        };
        store.save(&config).unwrap();
        assert_eq!(store.load().unwrap(), Some(config));
        #[cfg(unix)]
        {
            use std::os::unix::fs::PermissionsExt;
            let mode = fs::metadata(dir.join("config.json"))
                .unwrap()
                .permissions()
                .mode();
            assert_eq!(mode & 0o777, 0o600);
        }
        fs::remove_dir_all(dir).unwrap();
    }

    #[test]
    fn broken_config_is_kept_aside() {
        let dir = temp_dir("broken");
        fs::write(dir.join("config.json"), b"{ not json").unwrap();
        let store = JsonConfigStore::new(&dir);
        assert_eq!(store.load().unwrap(), None);
        let kept = fs::read_dir(&dir).unwrap().flatten().any(|e| {
            e.file_name()
                .to_string_lossy()
                .starts_with("config.broken-")
        });
        assert!(kept);
        fs::remove_dir_all(dir).unwrap();
    }

    #[test]
    fn a_newer_versions_config_is_kept_aside_not_rewritten() {
        let dir = temp_dir("newer");
        fs::write(dir.join("config.json"), br#"{"version":99,"accounts":[]}"#).unwrap();
        let store = JsonConfigStore::new(&dir);
        assert_eq!(store.load().unwrap(), None);
        let kept = fs::read_dir(&dir)
            .unwrap()
            .flatten()
            .any(|e| e.file_name().to_string_lossy().starts_with("config.newer-"));
        assert!(kept);
        fs::remove_dir_all(dir).unwrap();
    }

    #[test]
    fn unknown_records_are_skipped_and_defaults_fill_gaps() {
        let dir = temp_dir("lenient");
        fs::write(
            dir.join("config.json"),
            br#"{"version":1,"accounts":[{"id":"BAD ID","kind":"codex"},{"id":"cursor","kind":"cursor"},{"id":"claude","kind":"claude"}],"settings":{"warningThreshold":5,"criticalThreshold":50}}"#,
        )
        .unwrap();
        let config = JsonConfigStore::new(&dir).load().unwrap().unwrap();
        assert_eq!(config.accounts.len(), 1);
        assert!(config.accounts[0].enabled && config.accounts[0].in_tray);
        assert_eq!(
            config.settings.thresholds,
            Thresholds::DEFAULT,
            "invalid thresholds fall back"
        );
        assert_eq!(
            config.settings.theme,
            Theme::Glass,
            "a file from before themes"
        );
        fs::remove_dir_all(dir).unwrap();
    }

    #[test]
    fn cache_round_trips() {
        let dir = temp_dir("cache");
        let store = JsonCacheStore::new(&dir);
        assert_eq!(store.load(), CacheData::default());
        let id = AccountId::new("claude").unwrap();
        let snapshot = UsageSnapshot {
            windows: vec![
                UsageWindow::new(
                    Some("Opus".into()),
                    10080,
                    12.5,
                    Some(Timestamp::from_millis(9)),
                )
                .unwrap(),
            ],
            measured_at: Timestamp::from_millis(5),
            source: SnapshotSource::History,
            identity: Some(AccountIdentity {
                email: Some("me@example.com".into()),
                ..AccountIdentity::default()
            }),
        };
        let mut alerts = AlertMemory::default();
        alerts.observe(
            &id,
            &snapshot,
            Thresholds::DEFAULT,
            Timestamp::from_millis(0),
        );
        let cache = CacheData {
            snapshots: vec![(id, snapshot)],
            alerts,
        };
        store.save(&cache).unwrap();
        assert_eq!(store.load(), cache);
        fs::write(dir.join("cache.json"), b"garbage").unwrap();
        assert_eq!(store.load(), CacheData::default());
        fs::remove_dir_all(dir).unwrap();
    }
}
