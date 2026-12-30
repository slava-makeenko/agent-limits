//! The wire format of the UI contract: mirrors `ui/api/types.ts` (camelCase). Change both
//! sides together.

use std::path::PathBuf;

use limits_application::ports::Discovery;
use limits_application::{
    AccountEntry, AccountPatch, ImportRequest, Language, NotificationPrefs, Settings, Theme,
    TrayMode,
};
use limits_domain::{
    AccountIdentity, HeadlineRule, Level, ProviderKind, Thresholds, Timestamp, UsageError,
    UsageWindow,
};
use serde::{Deserialize, Serialize};

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize)]
#[serde(rename_all = "camelCase")]
pub enum LevelDto {
    Normal,
    Warning,
    Critical,
}

impl From<Level> for LevelDto {
    fn from(level: Level) -> Self {
        match level {
            Level::Normal => Self::Normal,
            Level::Warning => Self::Warning,
            Level::Critical => Self::Critical,
        }
    }
}

#[derive(Debug, Clone, Serialize, PartialEq)]
#[serde(rename_all = "camelCase")]
pub struct WindowView {
    pub group: Option<String>,
    pub minutes: u32,
    pub remaining_percent: f64,
    pub resets_at: Option<i64>,
    pub current: bool,
    pub level: LevelDto,
}

#[derive(Debug, Clone, Serialize, PartialEq)]
#[serde(rename_all = "camelCase")]
pub struct IdentityDto {
    pub email: Option<String>,
    pub plan: Option<String>,
    pub organization: Option<String>,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize)]
#[serde(rename_all = "camelCase")]
pub enum StatusDto {
    Ok,
    Loading,
    SignedOut,
    NotInstalled,
    NoData,
    Error,
}

#[derive(Debug, Clone, Serialize, PartialEq)]
#[serde(rename_all = "camelCase")]
pub struct AccountView {
    pub id: String,
    pub kind: &'static str,
    pub label: String,
    pub custom_label: Option<String>,
    pub home: Option<String>,
    pub enabled: bool,
    pub in_tray: bool,
    pub status: StatusDto,
    pub error_detail: Option<String>,
    pub refreshing: bool,
    pub stale: bool,
    pub measured_at: Option<i64>,
    pub identity: Option<IdentityDto>,
    pub windows: Vec<WindowView>,
    pub headline: Option<WindowView>,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub enum LanguageDto {
    System,
    En,
    Ru,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub enum TrayModeDto {
    PerAccount,
    Combined,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub enum ThemeDto {
    Glass,
    Classic,
    Encoder,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub enum HeadlineDto {
    Tightest,
    Short,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct NotificationsDto {
    pub enabled: bool,
    pub warning: bool,
    pub critical: bool,
    pub restored: bool,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct SettingsDto {
    pub language: LanguageDto,
    pub warning_threshold: u8,
    pub critical_threshold: u8,
    pub notifications: NotificationsDto,
    pub tray_mode: TrayModeDto,
    pub headline: HeadlineDto,
    pub theme: ThemeDto,
    pub launch_at_login: bool,
    pub onboarding_completed: bool,
}

#[derive(Debug, Clone, Serialize, PartialEq)]
#[serde(rename_all = "camelCase")]
pub struct AppStateDto {
    pub accounts: Vec<AccountView>,
    pub settings: SettingsDto,
    pub platform: &'static str,
    pub version: &'static str,
}

#[derive(Debug, Clone, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct ProviderDto {
    pub kind: &'static str,
    pub installed: bool,
    pub path: Option<String>,
    pub supports_multiple_accounts: bool,
}

#[derive(Debug, Clone, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct DiscoveredDto {
    pub kind: &'static str,
    pub home: Option<String>,
    pub suggested_label: Option<String>,
    pub signed_in: bool,
    pub email: Option<String>,
    pub already_added: bool,
}

#[derive(Debug, Clone, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct DiscoveryDto {
    pub providers: Vec<ProviderDto>,
    pub accounts: Vec<DiscoveredDto>,
}

#[derive(Debug, Clone, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct ImportDto {
    pub kind: String,
    pub home: Option<String>,
    pub label: Option<String>,
}

#[derive(Debug, Clone, Copy, Default, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct PatchDto {
    pub enabled: Option<bool>,
    pub in_tray: Option<bool>,
}

#[derive(Debug, Clone, Serialize)]
#[serde(
    tag = "phase",
    rename_all = "camelCase",
    rename_all_fields = "camelCase"
)]
pub enum LoginEventDto {
    Started { account_id: String },
    Url { account_id: String, url: String },
    Succeeded { account_id: String },
    Failed { account_id: String, message: String },
    Cancelled { account_id: String },
}

#[derive(Debug, Clone, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct UpdateDto {
    pub version: String,
    pub notes: Option<String>,
}

// ---- Mapping ----

pub const fn platform() -> &'static str {
    if cfg!(target_os = "macos") {
        "macos"
    } else if cfg!(windows) {
        "windows"
    } else {
        "linux"
    }
}

impl From<&Settings> for SettingsDto {
    fn from(s: &Settings) -> Self {
        Self {
            language: match s.language {
                Language::System => LanguageDto::System,
                Language::En => LanguageDto::En,
                Language::Ru => LanguageDto::Ru,
            },
            warning_threshold: s.thresholds.warning(),
            critical_threshold: s.thresholds.critical(),
            notifications: NotificationsDto {
                enabled: s.notifications.enabled,
                warning: s.notifications.warning,
                critical: s.notifications.critical,
                restored: s.notifications.restored,
            },
            tray_mode: match s.tray_mode {
                TrayMode::PerAccount => TrayModeDto::PerAccount,
                TrayMode::Combined => TrayModeDto::Combined,
            },
            headline: match s.headline {
                HeadlineRule::Tightest => HeadlineDto::Tightest,
                HeadlineRule::Short => HeadlineDto::Short,
            },
            theme: ThemeDto::from(s.theme),
            launch_at_login: s.launch_at_login,
            onboarding_completed: s.onboarding_completed,
        }
    }
}

impl From<Theme> for ThemeDto {
    fn from(theme: Theme) -> Self {
        match theme {
            Theme::Glass => ThemeDto::Glass,
            Theme::Classic => ThemeDto::Classic,
            Theme::Encoder => ThemeDto::Encoder,
        }
    }
}

impl TryFrom<SettingsDto> for Settings {
    type Error = String;

    fn try_from(dto: SettingsDto) -> Result<Self, String> {
        let thresholds = Thresholds::new(dto.warning_threshold, dto.critical_threshold)
            .map_err(|e| e.to_string())?;
        Ok(Settings {
            language: match dto.language {
                LanguageDto::System => Language::System,
                LanguageDto::En => Language::En,
                LanguageDto::Ru => Language::Ru,
            },
            thresholds,
            notifications: NotificationPrefs {
                enabled: dto.notifications.enabled,
                warning: dto.notifications.warning,
                critical: dto.notifications.critical,
                restored: dto.notifications.restored,
            },
            tray_mode: match dto.tray_mode {
                TrayModeDto::PerAccount => TrayMode::PerAccount,
                TrayModeDto::Combined => TrayMode::Combined,
            },
            headline: match dto.headline {
                HeadlineDto::Tightest => HeadlineRule::Tightest,
                HeadlineDto::Short => HeadlineRule::Short,
            },
            theme: match dto.theme {
                ThemeDto::Glass => Theme::Glass,
                ThemeDto::Classic => Theme::Classic,
                ThemeDto::Encoder => Theme::Encoder,
            },
            launch_at_login: dto.launch_at_login,
            onboarding_completed: dto.onboarding_completed,
        })
    }
}

impl From<PatchDto> for AccountPatch {
    fn from(dto: PatchDto) -> Self {
        AccountPatch {
            enabled: dto.enabled,
            in_tray: dto.in_tray,
        }
    }
}

pub fn parse_kind(slug: &str) -> Result<ProviderKind, String> {
    ProviderKind::from_slug(slug).ok_or_else(|| format!("unknown provider {slug:?}"))
}

impl TryFrom<ImportDto> for ImportRequest {
    type Error = String;

    fn try_from(dto: ImportDto) -> Result<Self, String> {
        Ok(ImportRequest {
            kind: parse_kind(&dto.kind)?,
            home: dto.home.map(PathBuf::from),
            label: dto.label,
        })
    }
}

fn path_text(path: &std::path::Path) -> String {
    path.to_string_lossy().into_owned()
}

pub fn discovery(found: Discovery) -> DiscoveryDto {
    DiscoveryDto {
        providers: found
            .providers
            .into_iter()
            .map(|p| ProviderDto {
                kind: p.kind.slug(),
                installed: p.installed,
                path: p.path.as_deref().map(path_text),
                supports_multiple_accounts: p.kind.supports_multiple_accounts(),
            })
            .collect(),
        accounts: found
            .accounts
            .into_iter()
            .map(|a| DiscoveredDto {
                kind: a.kind.slug(),
                home: a.home.as_deref().map(path_text),
                suggested_label: a.suggested_label,
                signed_in: a.signed_in,
                email: a.email,
                already_added: a.already_added,
            })
            .collect(),
    }
}

fn window_view(window: &UsageWindow, thresholds: Thresholds, now: Timestamp) -> WindowView {
    WindowView {
        group: window.group.clone(),
        minutes: window.minutes,
        remaining_percent: window.remaining_percent(),
        resets_at: window.resets_at.map(Timestamp::as_millis),
        current: window.is_current(now),
        level: window.level(thresholds).into(),
    }
}

fn identity(identity: &AccountIdentity) -> IdentityDto {
    IdentityDto {
        email: identity.email.clone(),
        plan: identity.plan.clone(),
        organization: identity.organization.clone(),
    }
}

pub fn account_view(entry: &AccountEntry, settings: &Settings, now: Timestamp) -> AccountView {
    let usage = &entry.usage;
    let status = match (&usage.error, &usage.snapshot) {
        (Some(UsageError::NotInstalled), _) => StatusDto::NotInstalled,
        (Some(UsageError::SignedOut), _) => StatusDto::SignedOut,
        (Some(UsageError::NoData), _) => StatusDto::NoData,
        (Some(_), _) => StatusDto::Error,
        (None, Some(_)) => StatusDto::Ok,
        (None, None) => StatusDto::Loading,
    };
    let error_detail = match &usage.error {
        Some(UsageError::Failed(reason)) => Some(reason.clone()),
        Some(UsageError::Timeout) => Some("timed out".into()),
        _ => None,
    };
    let thresholds = settings.thresholds;
    let snapshot = usage.snapshot.as_ref();
    // Main pool first, then the grouped ones, each in the provider's order.
    let mut windows: Vec<&UsageWindow> = snapshot
        .map(|s| s.windows.iter().collect())
        .unwrap_or_default();
    windows.sort_by_key(|w| w.group.is_some());
    let account = &entry.account;
    AccountView {
        id: account.id.to_string(),
        kind: account.kind.slug(),
        label: account.display_label().to_owned(),
        custom_label: account.label.clone(),
        home: account.home.as_deref().map(path_text),
        enabled: account.enabled,
        in_tray: account.in_tray,
        status,
        error_detail,
        refreshing: entry.refreshing,
        stale: entry.stale,
        measured_at: snapshot.map(|s| s.measured_at.as_millis()),
        identity: snapshot.and_then(|s| s.identity.as_ref()).map(identity),
        windows: windows
            .iter()
            .map(|w| window_view(w, thresholds, now))
            .collect(),
        headline: snapshot
            .and_then(|s| s.headline(now, settings.headline))
            .map(|w| window_view(w, thresholds, now)),
    }
}

pub fn app_state(entries: &[AccountEntry], settings: &Settings, now: Timestamp) -> AppStateDto {
    AppStateDto {
        accounts: entries
            .iter()
            .map(|e| account_view(e, settings, now))
            .collect(),
        settings: settings.into(),
        platform: platform(),
        version: env!("CARGO_PKG_VERSION"),
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use limits_domain::{Account, AccountId, AccountUsage, SnapshotSource, UsageSnapshot};

    fn entry(usage: AccountUsage) -> AccountEntry {
        AccountEntry {
            account: Account::new(
                AccountId::new("claude").unwrap(),
                ProviderKind::Claude,
                None,
            ),
            usage,
            refreshing: false,
            signing_in: false,
            stale: false,
        }
    }

    #[test]
    fn serializes_to_the_ui_contract() {
        let snapshot = UsageSnapshot {
            windows: vec![
                UsageWindow::new(Some("Opus".into()), 10080, 20.0, None).unwrap(),
                UsageWindow::new(None, 300, 75.0, Some(Timestamp::from_millis(10_000))).unwrap(),
            ],
            measured_at: Timestamp::from_millis(1),
            source: SnapshotSource::Live,
            identity: None,
        };
        let view = account_view(
            &entry(AccountUsage::with_snapshot(Some(snapshot))),
            &Settings::default(),
            Timestamp::from_millis(5),
        );
        let json = serde_json::to_value(&view).unwrap();
        assert_eq!(json["status"], "ok");
        assert_eq!(json["kind"], "claude");
        assert_eq!(
            json["windows"][0]["group"],
            serde_json::Value::Null,
            "main pool first"
        );
        assert_eq!(json["windows"][0]["level"], "warning");
        assert_eq!(json["windows"][0]["remainingPercent"], 25.0);
        assert_eq!(json["headline"]["minutes"], 300);
        assert!(json.get("customLabel").is_some() && json.get("errorDetail").is_some());
    }

    #[test]
    fn maps_statuses() {
        let status = |error: Option<UsageError>, has_snapshot: bool| {
            let snapshot = has_snapshot.then(|| UsageSnapshot {
                windows: vec![UsageWindow::new(None, 300, 1.0, None).unwrap()],
                measured_at: Timestamp::from_millis(0),
                source: SnapshotSource::Live,
                identity: None,
            });
            let usage = AccountUsage {
                snapshot,
                error,
                last_attempt: None,
            };
            account_view(
                &entry(usage),
                &Settings::default(),
                Timestamp::from_millis(0),
            )
            .status
        };
        assert_eq!(status(None, false), StatusDto::Loading);
        assert_eq!(status(None, true), StatusDto::Ok);
        assert_eq!(
            status(Some(UsageError::SignedOut), true),
            StatusDto::SignedOut
        );
        assert_eq!(
            status(Some(UsageError::NotInstalled), false),
            StatusDto::NotInstalled
        );
        assert_eq!(status(Some(UsageError::Timeout), true), StatusDto::Error);
    }

    #[test]
    fn settings_round_trip_and_validate() {
        let dto = SettingsDto::from(&Settings::default());
        let json = serde_json::to_value(&dto).unwrap();
        assert_eq!(json["trayMode"], "perAccount");
        assert_eq!(json["language"], "system");
        assert_eq!(json["theme"], "glass");
        let back: SettingsDto = serde_json::from_value(json).unwrap();
        assert_eq!(Settings::try_from(back).unwrap(), Settings::default());
        let invalid = SettingsDto {
            warning_threshold: 10,
            critical_threshold: 30,
            ..dto
        };
        assert!(Settings::try_from(invalid).is_err());
    }

    #[test]
    fn login_events_are_tagged_by_phase() {
        let event = LoginEventDto::Url {
            account_id: "codex".into(),
            url: "https://x".into(),
        };
        let json = serde_json::to_value(event).unwrap();
        assert_eq!(
            json,
            serde_json::json!({ "phase": "url", "accountId": "codex", "url": "https://x" })
        );
    }
}
