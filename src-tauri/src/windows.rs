//! The two windows: the panel under the tray icon and the settings window.

use std::sync::Mutex;
use std::time::{Duration, Instant};

use tauri::{
    AppHandle, Emitter, Manager, PhysicalPosition, Rect, WebviewUrl, WebviewWindow,
    WebviewWindowBuilder,
};

pub const PANEL: &str = "panel";
pub const SETTINGS: &str = "settings";
const PANEL_WIDTH: f64 = 320.0;
const PANEL_MAX_HEIGHT: f64 = 560.0;

/// When the panel was last shown or hidden: a click on the tray icon first blurs the
/// open panel (hiding it), and must then not show it again at once.
#[derive(Default)]
pub struct PanelState {
    hidden_at: Mutex<Option<Instant>>,
    shown_at: Mutex<Option<Instant>>,
}

fn panel_state(app: &AppHandle) -> tauri::State<'_, PanelState> {
    app.state::<PanelState>()
}

pub fn create_panel(app: &AppHandle) -> tauri::Result<WebviewWindow> {
    let builder = WebviewWindowBuilder::new(app, PANEL, WebviewUrl::App("index.html".into()))
        .title("Agent Limits")
        .inner_size(PANEL_WIDTH, 360.0)
        .resizable(false)
        .decorations(false)
        .transparent(true)
        .shadow(false)
        .skip_taskbar(true)
        .always_on_top(true)
        .visible(false)
        .focused(false);
    let panel = builder.build()?;
    #[cfg(target_os = "macos")]
    macos::float_over_full_screen(&panel);
    Ok(panel)
}

/// Debug builds only: show the windows without taking focus, on every Space, so that
/// screenshots of a running app can check them (`AGENT_LIMITS_DEV_SHOW=1`).
#[cfg(debug_assertions)]
pub fn dev_show(app: &AppHandle) {
    open_settings(app, None);
    for label in [PANEL, SETTINGS] {
        if let Some(window) = app.get_webview_window(label) {
            #[cfg(target_os = "macos")]
            macos::float_over_full_screen(&window);
            if label == PANEL {
                place(app, &window, None);
            }
            let _ = window.show();
        }
    }
}

#[cfg(target_os = "macos")]
#[allow(unsafe_code)]
mod macos {
    use objc2::MainThreadMarker;
    use objc2_app_kit::{NSWindow, NSWindowCollectionBehavior};
    use tauri::WebviewWindow;

    /// A menu bar panel opens on top of whatever Space is shown, full-screen apps
    /// included (Tauri's "all workspaces" leaves out full-screen Spaces).
    pub fn float_over_full_screen(window: &WebviewWindow) {
        let target = window.clone();
        let apply = move || {
            let Some(_main) = MainThreadMarker::new() else {
                return;
            };
            let Ok(pointer) = target.ns_window() else {
                return;
            };
            // SAFETY: `ns_window` is the live NSWindow behind this Tauri window, kept alive
            // by `target` for the duration of the call, and we are on the main thread.
            let ns_window = unsafe { &*pointer.cast::<NSWindow>() };
            let behavior = ns_window.collectionBehavior()
                | NSWindowCollectionBehavior::CanJoinAllSpaces
                | NSWindowCollectionBehavior::FullScreenAuxiliary;
            ns_window.setCollectionBehavior(behavior);
        };
        if MainThreadMarker::new().is_some() {
            apply();
        } else if let Err(error) = window.run_on_main_thread(apply) {
            log::warn!("panel not set to float over full-screen apps: {error}");
        }
    }
}

pub fn hide_panel(app: &AppHandle) {
    if let Some(panel) = app.get_webview_window(PANEL)
        && panel.is_visible().unwrap_or(false)
    {
        let _ = panel.hide();
        *panel_state(app)
            .hidden_at
            .lock()
            .unwrap_or_else(|p| p.into_inner()) = Some(Instant::now());
    }
}

/// The panel lost focus. Ignored right after showing it: focusing can blur first.
pub fn panel_blurred(app: &AppHandle) {
    let just_shown = panel_state(app)
        .shown_at
        .lock()
        .unwrap_or_else(|p| p.into_inner())
        .is_some_and(|at| at.elapsed() < Duration::from_millis(300));
    if !just_shown {
        hide_panel(app);
    }
}

pub fn toggle_panel(app: &AppHandle, anchor: Option<Rect>) {
    let Some(panel) = app.get_webview_window(PANEL) else {
        return;
    };
    if panel.is_visible().unwrap_or(false) {
        hide_panel(app);
        return;
    }
    let just_hidden = panel_state(app)
        .hidden_at
        .lock()
        .unwrap_or_else(|p| p.into_inner())
        .is_some_and(|at| at.elapsed() < Duration::from_millis(250));
    if !just_hidden {
        show_panel(app, anchor);
    }
}

pub fn show_panel(app: &AppHandle, anchor: Option<Rect>) {
    let Some(panel) = app.get_webview_window(PANEL) else {
        return;
    };
    place(app, &panel, anchor);
    *panel_state(app)
        .shown_at
        .lock()
        .unwrap_or_else(|p| p.into_inner()) = Some(Instant::now());
    let _ = panel.show();
    let _ = panel.set_focus();
}

/// The UI measured its content: the panel window takes that height.
pub fn fit_panel(app: &AppHandle, height: f64) {
    let Some(panel) = app.get_webview_window(PANEL) else {
        return;
    };
    let height = height.clamp(120.0, PANEL_MAX_HEIGHT);
    let _ = panel.set_size(tauri::LogicalSize::new(PANEL_WIDTH, height));
}

/// Under the tray icon (menu bar or a top taskbar), above it (bottom taskbar), inside the
/// screen's work area. Without an anchor (Linux reports no icon position): top right.
fn place(app: &AppHandle, panel: &WebviewWindow, anchor: Option<Rect>) {
    let scale = panel.scale_factor().unwrap_or(1.0);
    let Ok(size) = panel.outer_size() else { return };
    let (width, height) = (f64::from(size.width), f64::from(size.height));
    let gap = 6.0 * scale;
    let anchor = anchor.map(|rect| {
        (
            rect.position.to_physical::<f64>(scale),
            rect.size.to_physical::<f64>(scale),
        )
    });
    let monitor = anchor
        .and_then(|(p, s)| {
            app.monitor_from_point(p.x + s.width / 2.0, p.y + s.height / 2.0)
                .ok()
                .flatten()
        })
        .or_else(|| app.primary_monitor().ok().flatten());
    let Some(monitor) = monitor else { return };
    let area = monitor.work_area();
    let (left, top) = (f64::from(area.position.x), f64::from(area.position.y));
    let (right, bottom) = (
        left + f64::from(area.size.width),
        top + f64::from(area.size.height),
    );
    let (x, y) = match anchor {
        Some((p, s)) => {
            let x = p.x + s.width / 2.0 - width / 2.0;
            let upper_half = p.y + s.height / 2.0 < (top + bottom) / 2.0;
            let y = if upper_half {
                (p.y + s.height).max(top) + gap
            } else {
                p.y.min(bottom) - height - gap
            };
            (x, y)
        }
        None => (right - width - gap, top + gap),
    };
    let x = x.clamp(left + gap, (right - width - gap).max(left + gap));
    let y = y.clamp(top, (bottom - height).max(top));
    let _ = panel.set_position(PhysicalPosition::new(x.round() as i32, y.round() as i32));
}

/// Shows the settings window (creates it the first time) on `section`.
pub fn open_settings(app: &AppHandle, section: Option<&str>) {
    hide_panel(app);
    if let Some(window) = app.get_webview_window(SETTINGS) {
        let _ = window.unminimize();
        let _ = window.show();
        let _ = window.set_focus();
        if let Some(section) = section {
            let _ = window.emit("navigate", section);
        }
        return;
    }
    // While settings are open the app has a Dock icon and a place in Cmd-Tab.
    #[cfg(target_os = "macos")]
    let _ = app.set_activation_policy(tauri::ActivationPolicy::Regular);
    // The page reads the section from its address: an event could arrive before it listens.
    let page = section.map_or_else(
        || "index.html".to_owned(),
        |s| format!("index.html?section={s}"),
    );
    let built = WebviewWindowBuilder::new(app, SETTINGS, WebviewUrl::App(page.into()))
        .title("Agent Limits")
        .inner_size(640.0, 600.0)
        .min_inner_size(560.0, 480.0)
        .center()
        .focused(true)
        .build();
    match built {
        Ok(window) => {
            let _ = window.set_focus();
        }
        Err(error) => log::error!("settings window: {error}"),
    }
}

/// The settings window closed: back to a menu bar–only app on macOS.
pub fn settings_closed(app: &AppHandle) {
    #[cfg(target_os = "macos")]
    let _ = app.set_activation_policy(tauri::ActivationPolicy::Accessory);
    #[cfg(not(target_os = "macos"))]
    let _ = app;
}
