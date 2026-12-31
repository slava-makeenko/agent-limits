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
const PER_PROVIDER: &str = "provider:";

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

/// Whether the account's number is still worth showing: the last reading of an account
/// that failed to refresh stays (dimmed); one that is signed out, without its CLI or with
/// no limits reported no longer stands for anything.
fn has_number(account: &AccountView) -> bool {
    !matches!(
        account.status,
        StatusDto::SignedOut | StatusDto::NotInstalled | StatusDto::NoData
    )
}

/// A reading to trust: refreshed and not out of date.
fn fresh(account: &AccountView) -> bool {
    account.status == StatusDto::Ok && !account.stale
}

fn item(account: &AccountView, initial: Option<char>) -> TrayItem {
    let headline = account
        .headline
        .as_ref()
        .filter(|w| w.current && has_number(account));
    TrayItem {
        kind: ProviderKind::from_slug(account.kind),
        initial,
        percent: headline.map(|w| w.remaining_percent.round().clamp(0.0, 100.0) as u8),
        level: headline.map_or(LevelDto::Normal, |w| w.level),
        dim: account.stale || account.status != StatusDto::Ok,
    }
}

/// The tightest of `accounts`, under `kind`'s glyph (`None`: the app's own).
fn tightest(accounts: &[&AccountView], kind: Option<ProviderKind>) -> TrayItem {
    let fallback = accounts.first().map_or(
        TrayItem {
            kind: None,
            initial: None,
            percent: None,
            level: LevelDto::Normal,
            dim: false,
        },
        |a| item(a, None),
    );
    // Fresh readings first: an old 2% of a failing account must not hide a fresh 40%.
    let lowest = |pick: &dyn Fn(&AccountView) -> bool| {
        accounts
            .iter()
            .filter(|a| pick(a))
            .map(|a| item(a, None))
            .filter(|i| i.percent.is_some())
            .min_by_key(|i| i.percent)
    };
    let tightest = lowest(&fresh).or_else(|| lowest(&|_| true));
    TrayItem {
        kind,
        initial: None,
        ..tightest.unwrap_or(fallback)
    }
}

/// Up to this many accounts get an entry each; past it, every provider gets one.
const SMART_LIMIT: usize = 3;

/// One place in the tray and the accounts it stands for.
struct Slot<'a> {
    id: String,
    accounts: Vec<&'a AccountView>,
    item: TrayItem,
}

/// The smart "each account" mode: up to three accounts each in their own place (a letter
/// tells two of one provider apart); more than that, one place per provider showing its
/// tightest account, so the menu bar never grows past three.
fn slots<'a>(visible: &[&'a AccountView]) -> Vec<Slot<'a>> {
    if visible.len() <= SMART_LIMIT {
        return visible
            .iter()
            .zip(initials(visible))
            .map(|(a, initial)| Slot {
                id: format!("{PER_ACCOUNT}{}", a.id),
                accounts: vec![a],
                item: item(a, initial),
            })
            .collect();
    }
    let mut groups: Vec<Vec<&AccountView>> = Vec::new();
    for account in visible {
        match groups.iter_mut().find(|g| g[0].kind == account.kind) {
            Some(group) => group.push(account),
            None => groups.push(vec![account]),
        }
    }
    groups
        .into_iter()
        .map(|accounts| {
            let kind = accounts[0].kind;
            Slot {
                id: format!("{PER_PROVIDER}{kind}"),
                item: tightest(&accounts, ProviderKind::from_slug(kind)),
                accounts,
            }
        })
        .collect()
}

/// "Antigravity (Gemini Models): 5 h 76% · 7 d 84%": the pool of the headline window
/// (the one the icon's number comes from), else the main pool, else the first group.
fn describe(account: &AccountView, lang: Lang) -> String {
    let group = account
        .headline
        .as_ref()
        .map(|w| w.group.clone())
        .or_else(|| {
            (!account.windows.iter().any(|w| w.group.is_none()))
                .then(|| account.windows.first().and_then(|w| w.group.clone()))
        })
        .flatten();
    let windows: Vec<String> = account
        .windows
        .iter()
        .filter(|w| w.group == group && has_number(account))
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
    match group {
        Some(group) => format!("{} ({group}): {numbers}", account.label),
        None => format!("{}: {numbers}", account.label),
    }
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
        let describe_all = |accounts: &[&AccountView]| {
            if accounts.is_empty() {
                "Agent Limits".to_owned()
            } else {
                accounts
                    .iter()
                    .map(|a| describe(a, lang))
                    .collect::<Vec<_>>()
                    .join("\n")
            }
        };
        if state.settings.tray_mode == TrayModeDto::Combined || visible.is_empty() {
            return vec![Entry {
                id: MAIN.into(),
                items: vec![tightest(&visible, None)],
                tooltip: describe_all(&visible),
            }];
        }
        let slots = slots(&visible);
        if cfg!(target_os = "macos") {
            return vec![Entry {
                id: MAIN.into(),
                items: slots.into_iter().map(|s| s.item).collect(),
                tooltip: describe_all(&visible),
            }];
        }
        slots
            .into_iter()
            .map(|slot| Entry {
                tooltip: describe_all(&slot.accounts),
                id: slot.id,
                items: vec![slot.item],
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
        let mut failed = false;
        for entry in &entries {
            let picture = if cfg!(target_os = "macos") {
                self.renderer.strip(&entry.items, dark)
            } else {
                entry.items.first().and_then(|i| self.renderer.badge(i))
            };
            let Some(picture) = picture else {
                failed = true;
                continue;
            };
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
                failed = true;
                log::warn!("tray entry {} not updated: {error}", entry.id);
            }
        }
        shown.ids = wanted;
        // A failed entry leaves the signature unset, so the next publish (within a minute)
        // tries again instead of taking the tray for done.
        shown.signature = if failed { String::new() } else { signature };
        shown.lang = (!failed).then_some(lang).or(shown.lang);
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::dto::WindowView;

    fn account(id: &str, kind: &'static str, label: &str, percent: f64) -> AccountView {
        let headline = WindowView {
            group: None,
            minutes: 300,
            remaining_percent: percent,
            resets_at: None,
            current: true,
            level: LevelDto::Normal,
        };
        AccountView {
            id: id.into(),
            kind,
            label: label.into(),
            custom_label: None,
            home: None,
            enabled: true,
            in_tray: true,
            status: StatusDto::Ok,
            error_detail: None,
            refreshing: false,
            stale: false,
            measured_at: None,
            identity: None,
            windows: vec![headline.clone()],
            headline: Some(headline),
        }
    }

    #[test]
    fn up_to_three_accounts_each_get_a_place() {
        let accounts = [
            account("a", "codex", "work", 96.0),
            account("b", "codex", "personal", 64.0),
            account("c", "claude", "Claude", 23.0),
        ];
        let visible: Vec<&AccountView> = accounts.iter().collect();
        let slots = slots(&visible);
        let items: Vec<_> = slots
            .iter()
            .map(|s| (s.item.initial, s.item.percent))
            .collect();
        assert_eq!(
            items,
            [
                (Some('W'), Some(96)),
                (Some('P'), Some(64)),
                (None, Some(23))
            ]
        );
        assert_eq!(slots[0].id, "account:a");
    }

    #[test]
    fn more_than_three_fold_into_providers_with_their_tightest() {
        let accounts = [
            account("a", "codex", "work", 96.0),
            account("b", "claude", "Claude", 23.0),
            account("c", "codex", "personal", 64.0),
            account("d", "codex", "spare", 81.0),
        ];
        let visible: Vec<&AccountView> = accounts.iter().collect();
        let slots = slots(&visible);
        let items: Vec<_> = slots
            .iter()
            .map(|s| (s.id.as_str(), s.item.kind, s.item.initial, s.item.percent))
            .collect();
        assert_eq!(
            items,
            [
                ("provider:codex", Some(ProviderKind::Codex), None, Some(64)),
                (
                    "provider:claude",
                    Some(ProviderKind::Claude),
                    None,
                    Some(23)
                ),
            ]
        );
        assert_eq!(slots[0].accounts.len(), 3);
    }

    #[test]
    fn a_fresh_reading_beats_an_old_lower_one() {
        let mut failing = account("a", "codex", "work", 2.0);
        failing.status = StatusDto::Error;
        let fine = account("b", "codex", "personal", 40.0);
        let item = tightest(&[&failing, &fine], None);
        assert_eq!(item.percent, Some(40));
        // With nothing fresh, the last reading still shows, dimmed.
        let item = tightest(&[&failing], None);
        assert_eq!((item.percent, item.dim), (Some(2), true));
    }

    #[test]
    fn a_signed_out_account_drops_its_old_number() {
        let mut out = account("a", "codex", "work", 12.0);
        out.status = StatusDto::SignedOut;
        assert_eq!(item(&out, None).percent, None);
        assert_eq!(describe(&out, Lang::En), "work: —");
    }

    #[test]
    fn the_tooltip_names_the_pool_of_a_grouped_account() {
        let mut grouped = account("a", "antigravity", "Antigravity", 76.0);
        for window in grouped.windows.iter_mut().chain(grouped.headline.as_mut()) {
            window.group = Some("Gemini Models".into());
        }
        assert_eq!(
            describe(&grouped, Lang::En),
            "Antigravity (Gemini Models): 5 h 76%"
        );
    }

    #[test]
    fn a_provider_without_numbers_keeps_its_state() {
        let mut quiet = account("a", "codex", "work", 50.0);
        quiet.headline = None;
        quiet.status = StatusDto::SignedOut;
        let item = tightest(&[&quiet], Some(ProviderKind::Codex));
        assert_eq!(item.percent, None);
        assert!(item.dim);
    }
}
