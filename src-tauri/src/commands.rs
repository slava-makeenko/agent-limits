//! The commands the UI calls (`ui/api/tauri.ts`). Errors reach the UI as readable text.

use std::sync::Arc;

use limits_application::ports::Clock;
use limits_application::ports::SignInProgress;
use limits_application::{ImportRequest, LimitsService, RefreshMode, Settings};
use limits_domain::AccountId;
use limits_infrastructure::SystemClock;
use tauri::{AppHandle, Emitter, Manager, State};
use tauri_plugin_autostart::ManagerExt as _;
use tauri_plugin_opener::OpenerExt as _;
use tauri_plugin_updater::UpdaterExt as _;

use crate::dto::{
    self, AppStateDto, DiscoveryDto, ImportDto, LoginEventDto, PatchDto, SettingsDto, UpdateDto,
};
use crate::events::Signal;
use crate::windows;

/// What the commands work with, kept in Tauri's state.
pub struct Core {
    pub service: Arc<LimitsService>,
    pub signal: Arc<Signal>,
}

type Result<T> = std::result::Result<T, String>;

fn id(raw: &str) -> Result<AccountId> {
    AccountId::new(raw).map_err(|e| e.to_string())
}

#[tauri::command]
pub fn get_state(core: State<'_, Core>) -> AppStateDto {
    let service = &core.service;
    dto::app_state(&service.entries(), &service.settings(), SystemClock.now())
}

#[tauri::command]
pub fn refresh(core: State<'_, Core>, account_id: Option<String>) -> Result<()> {
    let service = core.service.clone();
    let target = account_id.as_deref().map(id).transpose()?;
    tauri::async_runtime::spawn(async move {
        match target {
            Some(id) => service.refresh(&id, RefreshMode::Force).await,
            None => service.refresh_all(RefreshMode::Force).await,
        }
    });
    Ok(())
}

#[tauri::command]
pub fn panel_opened(core: State<'_, Core>) {
    let service = core.service.clone();
    tauri::async_runtime::spawn(async move { service.panel_opened().await });
}

#[tauri::command]
pub fn hide_panel(app: AppHandle) {
    windows::hide_panel(&app);
}

#[tauri::command]
pub fn fit_panel(app: AppHandle, height: f64) {
    if height.is_finite() {
        windows::fit_panel(&app, height);
    }
}

/// Async: Tauri runs it off the main thread, where creating a window can't deadlock on
/// Windows (see `windows::open_settings_soon`).
#[tauri::command]
pub async fn open_settings(app: AppHandle, section: Option<String>) {
    let section = section.filter(|s| matches!(s.as_str(), "accounts" | "general" | "about"));
    windows::open_settings(&app, section.as_deref());
}

fn open_https(app: &AppHandle, url: &str) -> Result<()> {
    // Only web pages: never a file, an app link or a script.
    if !url.starts_with("https://") {
        return Err("only https links can be opened".into());
    }
    app.opener()
        .open_url(url, None::<&str>)
        .map_err(|e| e.to_string())
}

#[tauri::command]
pub fn open_usage_page(app: AppHandle, kind: String) -> Result<()> {
    let url = match dto::parse_kind(&kind)? {
        limits_domain::ProviderKind::Codex => "https://chatgpt.com/codex/settings/usage",
        limits_domain::ProviderKind::Claude => "https://claude.ai/settings/usage",
        limits_domain::ProviderKind::Antigravity => "https://antigravity.google/",
    };
    open_https(&app, url)
}

#[tauri::command]
pub fn open_url(app: AppHandle, url: String) -> Result<()> {
    open_https(&app, &url)
}

#[tauri::command]
pub fn quit(app: AppHandle) {
    app.exit(0);
}

#[tauri::command]
pub async fn discover(core: State<'_, Core>) -> Result<DiscoveryDto> {
    Ok(dto::discovery(core.service.discover().await))
}

#[tauri::command]
pub fn import_accounts(core: State<'_, Core>, accounts: Vec<ImportDto>) -> Result<()> {
    let requests = accounts
        .into_iter()
        .map(ImportRequest::try_from)
        .collect::<Result<Vec<_>>>()?;
    core.service.import(requests).map_err(|e| e.to_string())?;
    let service = core.service.clone();
    tauri::async_runtime::spawn(async move { service.refresh_all(RefreshMode::IfDue).await });
    Ok(())
}

/// Runs the CLI's sign-in in the background, reporting progress as `login-event`s.
fn start_sign_in(app: &AppHandle, service: Arc<LimitsService>, account: AccountId) {
    let app = app.clone();
    let account_id = account.to_string();
    let _ = app.emit(
        "login-event",
        LoginEventDto::Started {
            account_id: account_id.clone(),
        },
    );
    tauri::async_runtime::spawn(async move {
        let reporter = app.clone();
        let reported_id = account_id.clone();
        let progress = move |step: SignInProgress| {
            let SignInProgress::Url(url) = step;
            let _ = reporter.emit(
                "login-event",
                LoginEventDto::Url {
                    account_id: reported_id.clone(),
                    url,
                },
            );
        };
        let event = match service.sign_in(&account, &progress).await {
            Ok(()) => LoginEventDto::Succeeded { account_id },
            Err(limits_application::ports::SignInError::Cancelled) => {
                LoginEventDto::Cancelled { account_id }
            }
            Err(error) => LoginEventDto::Failed {
                account_id,
                message: error.to_string(),
            },
        };
        let _ = app.emit("login-event", event);
    });
}

#[tauri::command]
pub fn add_account(
    app: AppHandle,
    core: State<'_, Core>,
    kind: String,
    label: Option<String>,
) -> Result<String> {
    let kind = dto::parse_kind(&kind)?;
    let account_id = core
        .service
        .create_account(kind, label.as_deref())
        .map_err(|e| e.to_string())?;
    start_sign_in(&app, core.service.clone(), account_id.clone());
    Ok(account_id.to_string())
}

#[tauri::command]
pub fn sign_in(app: AppHandle, core: State<'_, Core>, account_id: String) -> Result<()> {
    start_sign_in(&app, core.service.clone(), id(&account_id)?);
    Ok(())
}

#[tauri::command]
pub fn cancel_sign_in(core: State<'_, Core>, account_id: String) -> Result<()> {
    core.service.cancel_sign_in(&id(&account_id)?);
    Ok(())
}

#[tauri::command]
pub fn rename_account(
    core: State<'_, Core>,
    account_id: String,
    label: Option<String>,
) -> Result<()> {
    core.service
        .rename(&id(&account_id)?, label.as_deref())
        .map_err(|e| e.to_string())
}

#[tauri::command]
pub fn remove_account(core: State<'_, Core>, account_id: String) -> Result<()> {
    core.service
        .remove(&id(&account_id)?)
        .map_err(|e| e.to_string())
}

#[tauri::command]
pub fn update_account(core: State<'_, Core>, account_id: String, patch: PatchDto) -> Result<()> {
    core.service
        .update_account(&id(&account_id)?, patch.into())
        .map_err(|e| e.to_string())
}

#[tauri::command]
pub fn reorder_accounts(core: State<'_, Core>, ids: Vec<String>) -> Result<()> {
    let ids = ids.iter().map(|raw| id(raw)).collect::<Result<Vec<_>>>()?;
    core.service.reorder(&ids).map_err(|e| e.to_string())
}

/// Makes "launch at login" match the setting.
pub fn apply_autostart(app: &AppHandle, wanted: bool) {
    let launcher = app.autolaunch();
    let enabled = launcher.is_enabled().unwrap_or(!wanted);
    let result = match (wanted, enabled) {
        (true, false) => launcher.enable(),
        (false, true) => launcher.disable(),
        _ => Ok(()),
    };
    if let Err(error) = result {
        log::warn!("launch at login not changed: {error}");
    }
}

#[tauri::command]
pub fn update_settings(app: AppHandle, core: State<'_, Core>, settings: SettingsDto) -> Result<()> {
    let settings = Settings::try_from(settings)?;
    let launch = settings.launch_at_login;
    core.service
        .update_settings(settings)
        .map_err(|e| e.to_string())?;
    apply_autostart(&app, launch);
    Ok(())
}

#[tauri::command]
pub fn complete_onboarding(app: AppHandle, core: State<'_, Core>) -> Result<()> {
    core.service
        .complete_onboarding()
        .map_err(|e| e.to_string())?;
    if let Some(window) = app.get_webview_window(windows::SETTINGS) {
        let _ = window.close();
    }
    Ok(())
}

#[tauri::command]
pub async fn check_for_update(app: AppHandle) -> Result<Option<UpdateDto>> {
    let update = app
        .updater()
        .map_err(|e| e.to_string())?
        .check()
        .await
        .map_err(|e| e.to_string())?;
    Ok(update.map(|u| UpdateDto {
        version: u.version.clone(),
        notes: u.body.clone(),
    }))
}

#[tauri::command]
pub async fn install_update(app: AppHandle) -> Result<()> {
    let updater = app.updater().map_err(|e| e.to_string())?;
    let Some(update) = updater.check().await.map_err(|e| e.to_string())? else {
        return Err("no update available".into());
    };
    update
        .download_and_install(|_, _| {}, || {})
        .await
        .map_err(|e| e.to_string())?;
    app.restart();
}

/// A script error in a window, written to the app's log.
#[tauri::command]
pub fn report_ui_error(message: String) {
    let message: String = message.chars().take(2000).collect();
    log::error!("ui: {message}");
}
