//! The few texts the core shows itself: tray menu, tooltips and notifications.

use limits_application::Language;
use limits_domain::{Alert, AlertKind, FIVE_HOURS, Timestamp, WEEK};

#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub enum Lang {
    #[default]
    En,
    Ru,
}

pub fn resolve(language: Language) -> Lang {
    match language {
        Language::En => Lang::En,
        Language::Ru => Lang::Ru,
        Language::System => {
            let russian =
                sys_locale::get_locale().is_some_and(|l| l.to_lowercase().starts_with("ru"));
            if russian { Lang::Ru } else { Lang::En }
        }
    }
}

pub struct MenuTexts {
    pub show: &'static str,
    pub refresh: &'static str,
    pub settings: &'static str,
    pub quit: &'static str,
}

pub fn menu(lang: Lang) -> MenuTexts {
    match lang {
        Lang::En => MenuTexts {
            show: "Show limits",
            refresh: "Refresh",
            settings: "Settings…",
            quit: "Quit Agent Limits",
        },
        Lang::Ru => MenuTexts {
            show: "Показать лимиты",
            refresh: "Обновить",
            settings: "Настройки…",
            quit: "Выйти из Agent Limits",
        },
    }
}

/// Short window name: "5 h", "7 d".
pub fn period(lang: Lang, minutes: u32) -> String {
    let (h, d) = match lang {
        Lang::En => ("h", "d"),
        Lang::Ru => ("ч", "д"),
    };
    if minutes < 1_440 {
        format!("{} {h}", minutes / 60)
    } else {
        format!("{} {d}", minutes / 1_440)
    }
}

fn window_name(lang: Lang, minutes: u32) -> String {
    match (lang, minutes) {
        (Lang::En, FIVE_HOURS) => "5-hour limit".into(),
        (Lang::En, WEEK) => "Weekly limit".into(),
        (Lang::Ru, FIVE_HOURS) => "Лимит на 5 часов".into(),
        (Lang::Ru, WEEK) => "Недельный лимит".into(),
        (Lang::En, _) => format!("{} limit", period(lang, minutes)),
        (Lang::Ru, _) => format!("Лимит на {}", period(lang, minutes)),
    }
}

/// "in 2 h 14 m" / «через 2 ч 14 мин».
pub fn countdown(lang: Lang, millis: i64) -> String {
    let minutes = (millis.max(0) + 59_999) / 60_000;
    let (prefix, m, h, d) = match lang {
        Lang::En => ("in", "min", "h", "d"),
        Lang::Ru => ("через", "мин", "ч", "д"),
    };
    if minutes < 60 {
        format!("{prefix} {minutes} {m}")
    } else if minutes < 1_440 {
        format!("{prefix} {} {h} {} {m}", minutes / 60, minutes % 60)
    } else {
        format!(
            "{prefix} {} {d} {} {h}",
            minutes / 1_440,
            minutes % 1_440 / 60
        )
    }
}

/// Title and body of a notification.
pub fn alert(lang: Lang, alert: &Alert, label: &str, now: Timestamp) -> (String, String) {
    let percent = alert.remaining_percent.round() as i64;
    let mut window = window_name(lang, alert.window_minutes);
    if let Some(group) = &alert.group {
        window = format!("{window} · {group}");
    }
    let reset = alert
        .resets_at
        .map(|r| countdown(lang, now.millis_until(r)));
    match (lang, alert.kind) {
        (Lang::En, AlertKind::Warning) => (
            format!("{label}: {percent}% left"),
            reset.map_or(window.clone(), |r| format!("{window} · resets {r}")),
        ),
        (Lang::En, AlertKind::Critical) => (
            format!("{label}: only {percent}% left"),
            reset.map_or(window.clone(), |r| format!("{window} · resets {r}")),
        ),
        (Lang::En, AlertKind::Restored) => (
            format!("{label}: limit restored"),
            format!("{window} started over"),
        ),
        (Lang::Ru, AlertKind::Warning) => (
            format!("{label}: осталось {percent}%"),
            reset.map_or(window.clone(), |r| format!("{window} · сброс {r}")),
        ),
        (Lang::Ru, AlertKind::Critical) => (
            format!("{label}: осталось всего {percent}%"),
            reset.map_or(window.clone(), |r| format!("{window} · сброс {r}")),
        ),
        (Lang::Ru, AlertKind::Restored) => (
            format!("{label}: лимит восстановлен"),
            format!("{window} начался заново"),
        ),
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use limits_domain::AccountId;

    #[test]
    fn formats_countdowns() {
        assert_eq!(countdown(Lang::En, 14 * 60_000), "in 14 min");
        assert_eq!(countdown(Lang::En, (2 * 60 + 14) * 60_000), "in 2 h 14 min");
        assert_eq!(
            countdown(Lang::Ru, (4 * 1_440 + 3 * 60) * 60_000),
            "через 4 д 3 ч"
        );
        assert_eq!(countdown(Lang::En, -5), "in 0 min");
    }

    #[test]
    fn writes_notifications() {
        let alert_of = |kind| Alert {
            account: AccountId::new("codex").unwrap(),
            kind,
            window_minutes: FIVE_HOURS,
            group: None,
            remaining_percent: 8.4,
            resets_at: Some(Timestamp::from_millis(3_600_000)),
        };
        let (title, body) = alert(
            Lang::Ru,
            &alert_of(AlertKind::Critical),
            "Work",
            Timestamp::from_millis(0),
        );
        assert_eq!(title, "Work: осталось всего 8%");
        assert_eq!(body, "Лимит на 5 часов · сброс через 1 ч 0 мин");
        let (title, _) = alert(
            Lang::En,
            &alert_of(AlertKind::Restored),
            "Claude",
            Timestamp::from_millis(0),
        );
        assert_eq!(title, "Claude: limit restored");
    }
}
