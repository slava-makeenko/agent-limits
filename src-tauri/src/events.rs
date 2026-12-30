//! From the core to the person: state to the UI and the tray, alerts as notifications.

use std::sync::{Arc, Mutex};
use std::time::Duration;

use limits_application::LimitsService;
use limits_application::ports::{ChangeListener, Clock, Notifier};
use limits_domain::{Account, Alert};
use limits_infrastructure::SystemClock;
use tauri::{AppHandle, Emitter, Manager, Theme};
use tauri_plugin_notification::NotificationExt;
use tokio::sync::Notify;

use crate::dto;
use crate::i18n::{self, Lang};
use crate::tray::TrayManager;
use crate::windows::{self, PANEL};

/// Something changed; the publisher coalesces bursts into one update.
#[derive(Default)]
pub struct Signal(Notify);

impl ChangeListener for Signal {
    fn changed(&self) {
        self.0.notify_one();
    }
}

impl Signal {
    pub fn poke(&self) {
        self.0.notify_one();
    }
}

/// Language of the texts the core writes, as last published.
pub type SharedLang = Arc<Mutex<Lang>>;

pub struct SystemNotifier {
    app: AppHandle,
    lang: SharedLang,
}

impl SystemNotifier {
    pub fn new(app: AppHandle, lang: SharedLang) -> Self {
        Self { app, lang }
    }
}

impl Notifier for SystemNotifier {
    fn notify(&self, alert: &Alert, account: &Account) {
        let lang = *self.lang.lock().unwrap_or_else(|p| p.into_inner());
        let (title, body) = i18n::alert(lang, alert, account.display_label(), SystemClock.now());
        if let Err(error) = self
            .app
            .notification()
            .builder()
            .title(title)
            .body(body)
            .show()
        {
            log::warn!("notification not shown: {error}");
        }
    }
}

fn dark(app: &AppHandle) -> bool {
    app.get_webview_window(PANEL)
        .and_then(|w| w.theme().ok())
        .is_none_or(|theme| theme == Theme::Dark)
}

/// Sends the current state to every window and redraws the tray.
pub fn publish(app: &AppHandle, service: &LimitsService, tray: &TrayManager, lang: &SharedLang) {
    let settings = service.settings();
    let state = dto::app_state(&service.entries(), &settings, SystemClock.now());
    let current = i18n::resolve(settings.language);
    *lang.lock().unwrap_or_else(|p| p.into_inner()) = current;
    if let Err(error) = app.emit("state-changed", &state) {
        log::warn!("state not sent: {error}");
    }
    tray.update(app, &state, dark(app), current);
    windows::apply_look(app, settings.theme);
}

/// Publishes after each burst of changes, and once a minute anyway (countdowns, windows
/// that have reset meanwhile).
pub fn spawn_publisher(
    app: AppHandle,
    service: Arc<LimitsService>,
    signal: Arc<Signal>,
    tray: Arc<TrayManager>,
    lang: SharedLang,
) {
    tauri::async_runtime::spawn(async move {
        loop {
            tokio::select! {
                () = signal.0.notified() => {}
                () = tokio::time::sleep(Duration::from_secs(60)) => {}
            }
            tokio::time::sleep(Duration::from_millis(40)).await;
            publish(&app, &service, &tray, &lang);
        }
    });
}

/// The heartbeat: due reads and passed resets.
pub fn spawn_scheduler(service: Arc<LimitsService>) {
    tauri::async_runtime::spawn(async move {
        loop {
            service.tick().await;
            tokio::time::sleep(Duration::from_secs(15)).await;
        }
    });
}
