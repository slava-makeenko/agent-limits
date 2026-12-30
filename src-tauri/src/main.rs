//! Agent Limits: the Tauri shell. Composition root (wires adapters into the application
//! service), presentation (tray, windows, commands) and nothing else.

#![cfg_attr(not(debug_assertions), windows_subsystem = "windows")]

mod commands;
mod dto;
mod events;
mod i18n;
mod tray;
mod tray_render;
mod windows;

use std::collections::HashMap;
use std::sync::{Arc, Mutex};

use limits_application::ports::{AccountProvisioner, StoreError, UsageReader};
use limits_application::{Deps, LimitsService, RefreshMode, RefreshPolicy};
use limits_domain::{AccountId, ProviderKind};
use limits_infrastructure::{
    AntigravityReader, ClaudeReader, CliDiscovery, CliSignIn, CodexReader, HomeProvisioner,
    JsonCacheStore, JsonConfigStore, SystemClock, Toolbox,
};
use tauri::{Manager, RunEvent, WindowEvent};
use tauri_plugin_autostart::MacosLauncher;
use tauri_plugin_log::{RotationStrategy, Target, TargetKind, TimezoneStrategy};

use crate::commands::Core;
use crate::events::{Signal, SystemNotifier};
use crate::tray::TrayManager;
use crate::windows::{PANEL, PanelState, SETTINGS};

/// Without a home folder there is nowhere to put new account folders.
struct NoHome;

impl AccountProvisioner for NoHome {
    fn provision(&self, _: ProviderKind, _: &AccountId) -> Result<std::path::PathBuf, StoreError> {
        Err(StoreError("no home folder".into()))
    }
}

fn build_service(
    app: &tauri::AppHandle,
    signal: Arc<Signal>,
    lang: events::SharedLang,
) -> tauri::Result<Arc<LimitsService>> {
    let data_dir = app.path().app_data_dir()?;
    let tools = Arc::new(Toolbox::detect());
    let codex = Arc::new(CodexReader::new(tools.clone()));
    let claude = Arc::new(ClaudeReader::new(tools.clone()));
    let antigravity = Arc::new(AntigravityReader::new(tools.clone()));
    let mut readers: HashMap<ProviderKind, Arc<dyn UsageReader>> = HashMap::new();
    readers.insert(ProviderKind::Codex, codex.clone());
    readers.insert(ProviderKind::Claude, claude.clone());
    readers.insert(ProviderKind::Antigravity, antigravity.clone());
    let provisioner: Arc<dyn AccountProvisioner> = match HomeProvisioner::new() {
        Some(p) => Arc::new(p),
        None => Arc::new(NoHome),
    };
    Ok(Arc::new(LimitsService::new(Deps {
        readers,
        config: Arc::new(JsonConfigStore::new(&data_dir)),
        cache: Arc::new(JsonCacheStore::new(&data_dir)),
        clock: Arc::new(SystemClock),
        notifier: Arc::new(SystemNotifier::new(app.clone(), lang)),
        listener: signal,
        discovery: Arc::new(CliDiscovery::new(tools.clone(), codex, claude, antigravity)),
        provisioner,
        sign_in: Arc::new(CliSignIn::new(tools)),
        policy: RefreshPolicy::default(),
    })))
}

fn main() {
    let app = tauri::Builder::default()
        // First: a second launch only brings the settings forward.
        .plugin(tauri_plugin_single_instance::init(|app, _args, _cwd| {
            windows::open_settings(app, None);
        }))
        .plugin(
            tauri_plugin_log::Builder::new()
                .level(if cfg!(debug_assertions) {
                    log::LevelFilter::Debug
                } else {
                    log::LevelFilter::Info
                })
                .level_for("tao", log::LevelFilter::Warn)
                .level_for("wry", log::LevelFilter::Warn)
                .targets([
                    Target::new(TargetKind::Stdout),
                    Target::new(TargetKind::LogDir { file_name: None }),
                ])
                .timezone_strategy(TimezoneStrategy::UseLocal)
                .max_file_size(512 * 1024)
                .rotation_strategy(RotationStrategy::KeepOne)
                .build(),
        )
        .plugin(tauri_plugin_notification::init())
        .plugin(tauri_plugin_opener::init())
        .plugin(tauri_plugin_autostart::init(
            MacosLauncher::LaunchAgent,
            None,
        ))
        .plugin(tauri_plugin_updater::Builder::new().build())
        .manage(PanelState::default())
        .setup(|app| {
            #[cfg(target_os = "macos")]
            app.set_activation_policy(tauri::ActivationPolicy::Accessory);

            let handle = app.handle().clone();
            let signal = Arc::new(Signal::default());
            let lang: events::SharedLang = Arc::new(Mutex::new(i18n::Lang::default()));
            let service = build_service(&handle, signal.clone(), lang.clone())?;
            let tray = Arc::new(TrayManager::new());
            app.manage(Core {
                service: service.clone(),
                signal: signal.clone(),
            });

            windows::create_panel(&handle)?;
            events::publish(&handle, &service, &tray, &lang);
            events::spawn_publisher(handle.clone(), service.clone(), signal, tray, lang);
            events::spawn_scheduler(service.clone());
            commands::apply_autostart(&handle, service.settings().launch_at_login);

            if !service.settings().onboarding_completed {
                windows::open_settings(&handle, None);
            }
            #[cfg(debug_assertions)]
            if std::env::var_os("AGENT_LIMITS_DEV_SHOW").is_some() {
                windows::dev_show(&handle);
            }
            log::info!("started, {} accounts", service.entries().len());
            let first = service.clone();
            tauri::async_runtime::spawn(async move { first.refresh_all(RefreshMode::IfDue).await });
            Ok(())
        })
        .on_menu_event(|app, event| match event.id().as_ref() {
            tray::MENU_SHOW => windows::show_panel(app, None),
            tray::MENU_REFRESH => {
                let service = app.state::<Core>().service.clone();
                tauri::async_runtime::spawn(async move {
                    service.refresh_all(RefreshMode::Force).await
                });
            }
            tray::MENU_SETTINGS => windows::open_settings(app, None),
            tray::MENU_QUIT => app.exit(0),
            _ => {}
        })
        .on_window_event(|window, event| match (window.label(), event) {
            (PANEL, WindowEvent::Focused(false)) => windows::panel_blurred(window.app_handle()),
            (PANEL, WindowEvent::ThemeChanged(_)) => {
                window.app_handle().state::<Core>().signal.poke()
            }
            (PANEL, WindowEvent::CloseRequested { api, .. }) => {
                api.prevent_close();
                windows::hide_panel(window.app_handle());
            }
            (SETTINGS, WindowEvent::Destroyed) => windows::settings_closed(window.app_handle()),
            _ => {}
        })
        .invoke_handler(tauri::generate_handler![
            commands::get_state,
            commands::refresh,
            commands::panel_opened,
            commands::hide_panel,
            commands::fit_panel,
            commands::open_settings,
            commands::open_usage_page,
            commands::open_url,
            commands::quit,
            commands::discover,
            commands::import_accounts,
            commands::add_account,
            commands::sign_in,
            commands::cancel_sign_in,
            commands::rename_account,
            commands::remove_account,
            commands::update_account,
            commands::reorder_accounts,
            commands::update_settings,
            commands::complete_onboarding,
            commands::check_for_update,
            commands::install_update,
            commands::report_ui_error,
        ])
        .build(tauri::generate_context!())
        .expect("failed to build the app");

    app.run(|_app, event| {
        // A tray app keeps running with every window closed; only Quit ends it.
        if let RunEvent::ExitRequested {
            api, code: None, ..
        } = event
        {
            api.prevent_exit();
        }
    });
}
