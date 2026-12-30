//! The menu bar / tray entries: what each shows and keeping them in step with the state.

use std::collections::BTreeSet;
use std::sync::Mutex;

use limits_domain::ProviderKind;
use tauri::image::Image;
use tauri::menu::{Menu, MenuItem, PredefinedMenuItem};
use tauri::tray::{MouseButton, MouseButtonState, TrayIcon, TrayIconBuilder, TrayIconEvent};
use tauri::{AppHandle, Wry};

use crate::dto::{AccountView, AppStateDto, LevelDto, StatusDto, TrayModeDto};
use crate::i18n::{self, Lang};
use crate::tray_render::{Renderer, TrayItem};
use crate::windows;

const MAIN: &str = "main";
const PER_ACCOUNT: &str = "account:";

/// Menu item ids, handled in `main.rs`.
pub const MENU_SHOW: &str = "show";
pub const MENU_REFRESH: &str = "refresh";
pub const MENU_SETTINGS: &str = "settings";
pub const MENU_QUIT: &str = "quit";

#[derive(Default)]
struct Shown {
    ids: BTreeSet<String>,
    signature: String,
    lang: Option<Lang>,
}

pub struct TrayManager {
    renderer: Renderer,
    shown: Mutex<Shown>,
}

struct Entry {
    id: String,
    items: Vec<TrayItem>,
    tooltip: String,
}

fn item(account: &AccountView, initial: Option<char>) -> TrayItem {
    let headline = account.headline.as_ref().filter(|w| w.current);
    TrayItem {
        kind: ProviderKind::from_slug(account.kind),
        initial,
        percent: headline.map(|w| w.remaining_percent.round().clamp(0.0, 100.0) as u8),
        level: headline.map_or(LevelDto::Normal, |w| w.level),
        dim: account.stale || account.status != StatusDto::Ok,
    }
}

/// The tightest of the accounts, under the app's own glyph.
fn combined(accounts: &[&AccountView]) -> TrayItem {
    let tightest = accounts
        .iter()
        .map(|a| item(a, None))
        .filter(|i| i.percent.is_some())
        .min_by_key(|i| i.percent);
    TrayItem {
        kind: None,
        initial: None,
        ..tightest.unwrap_or(TrayItem {
            kind: None,
            initial: None,
            percent: None,
            level: LevelDto::Normal,
            dim: false,
        })
    }
}

fn describe(account: &AccountView, lang: Lang) -> String {
    let windows: Vec<String> = account
        .windows
        .iter()
        .filter(|w| w.group.is_none())
        .map(|w| {
            let value = if w.current {
                format!("{}%", w.remaining_percent.round())
            } else {
                "—".into()
            };
            format!("{} {value}", i18n::period(lang, w.minutes))
        })
        .collect();
    let numbers = if windows.is_empty() {
        "—".to_owned()
    } else {
        windows.join(" · ")
    };
    format!("{}: {numbers}", account.label)
}

/// Two accounts of one provider in the strip get their name's first letter.
fn initials(accounts: &[&AccountView]) -> Vec<Option<char>> {
    accounts
        .iter()
        .map(|a| {
            let same_kind = accounts.iter().filter(|b| b.kind == a.kind).count();
            (same_kind > 1)
                .then(|| {
                    a.label
                        .chars()
                        .next()
                        .map(|c| c.to_uppercase().next().unwrap_or(c))
                })
                .flatten()
        })
        .collect()
}

fn menu(app: &AppHandle, lang: Lang) -> tauri::Result<Menu<Wry>> {
    let t = i18n::menu(lang);
    Menu::with_items(
        app,
        &[
            &MenuItem::with_id(app, MENU_SHOW, t.show, true, None::<&str>)?,
            &MenuItem::with_id(app, MENU_REFRESH, t.refresh, true, None::<&str>)?,
            &MenuItem::with_id(app, MENU_SETTINGS, t.settings, true, None::<&str>)?,
            &PredefinedMenuItem::separator(app)?,
            &MenuItem::with_id(app, MENU_QUIT, t.quit, true, None::<&str>)?,
        ],
    )
}

fn on_tray_event(tray: &TrayIcon, event: TrayIconEvent) {
    if let TrayIconEvent::Click {
        button: MouseButton::Left,
        button_state: MouseButtonState::Up,
        rect,
        ..
    } = event
    {
        windows::toggle_panel(tray.app_handle(), Some(rect));
    }
}

impl TrayManager {
    pub fn new() -> Self {
        Self {
            renderer: Renderer::new(),
            shown: Mutex::new(Shown::default()),
        }
    }

    fn entries(state: &AppStateDto, lang: Lang) -> Vec<Entry> {
        let visible: Vec<&AccountView> = state
            .accounts
            .iter()
            .filter(|a| a.enabled && a.in_tray)
            .collect();
        let tooltip_all = if visible.is_empty() {
            "Agent Limits".to_owned()
        } else {
            visible
                .iter()
                .map(|a| describe(a, lang))
                .collect::<Vec<_>>()
                .join("\n")
        };
        let combine = state.settings.tray_mode == TrayModeDto::Combined || visible.is_empty();
        if cfg!(target_os = "macos") {
            let items = if combine {
                vec![combined(&visible)]
            } else {
                visible
                    .iter()
                    .zip(initials(&visible))
                    .map(|(a, initial)| item(a, initial))
                    .collect()
            };
            return vec![Entry {
                id: MAIN.into(),
                items,
                tooltip: tooltip_all,
            }];
        }
        if combine {
            return vec![Entry {
                id: MAIN.into(),
                items: vec![combined(&visible)],
                tooltip: tooltip_all,
            }];
        }
        visible
            .iter()
            .map(|a| Entry {
                id: format!("{PER_ACCOUNT}{}", a.id),
                items: vec![item(a, None)],
                tooltip: describe(a, lang),
            })
            .collect()
    }

    /// Redraws the tray if what it shows changed.
    pub fn update(&self, app: &AppHandle, state: &AppStateDto, dark: bool, lang: Lang) {
        let entries = Self::entries(state, lang);
        let signature = format!(
            "{dark}{lang:?}{:?}",
            entries
                .iter()
                .map(|e| (&e.id, &e.items, &e.tooltip))
                .collect::<Vec<_>>()
        );
        let mut shown = self.shown.lock().unwrap_or_else(|p| p.into_inner());
        if shown.signature == signature {
            return;
        }
        let wanted: BTreeSet<String> = entries.iter().map(|e| e.id.clone()).collect();
        for gone in shown.ids.difference(&wanted) {
            let _ = app.remove_tray_by_id(gone.as_str());
        }
        let relabel = shown.lang != Some(lang);
        for entry in &entries {
            let picture = if cfg!(target_os = "macos") {
                self.renderer.strip(&entry.items, dark)
            } else {
                entry.items.first().and_then(|i| self.renderer.badge(i))
            };
            let Some(picture) = picture else { continue };
            let image = Image::new_owned(picture.rgba, picture.width, picture.height);
            let result = match app.tray_by_id(entry.id.as_str()) {
                Some(tray) => tray
                    .set_icon(Some(image))
                    .and_then(|()| tray.set_tooltip(Some(&entry.tooltip)))
                    .and_then(|()| {
                        if relabel {
                            tray.set_menu(Some(menu(app, lang)?))
                        } else {
                            Ok(())
                        }
                    }),
                None => menu(app, lang).and_then(|menu| {
                    TrayIconBuilder::with_id(entry.id.as_str())
                        .icon(image)
                        .tooltip(&entry.tooltip)
                        .menu(&menu)
                        .show_menu_on_left_click(false)
                        .on_tray_icon_event(on_tray_event)
                        .build(app)
                        .map(|_| ())
                }),
            };
            if let Err(error) = result {
                log::warn!("tray entry {} not updated: {error}", entry.id);
            }
        }
        shown.ids = wanted;
        shown.signature = signature;
        shown.lang = Some(lang);
    }
}
