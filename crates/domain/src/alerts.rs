use std::collections::BTreeMap;

use crate::{AccountId, Level, Thresholds, Timestamp, UsageSnapshot, UsageWindow};

/// What happened to a window that is worth a notification.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum AlertKind {
    /// Remaining share fell to the warning threshold or below.
    Warning,
    /// Remaining share fell to the critical threshold or below.
    Critical,
    /// A window that was low has started over (or was reset): the limit is back.
    Restored,
}

#[derive(Debug, Clone, PartialEq)]
pub struct Alert {
    pub account: AccountId,
    pub kind: AlertKind,
    pub window_minutes: u32,
    pub group: Option<String>,
    pub remaining_percent: f64,
    pub resets_at: Option<Timestamp>,
}

/// What was last seen of one window.
#[derive(Debug, Clone, PartialEq)]
pub struct WindowMemory {
    pub account: AccountId,
    pub minutes: u32,
    pub group: Option<String>,
    pub level: Level,
    pub remaining_percent: f64,
    pub resets_at: Option<Timestamp>,
}

/// The last level seen per window, so that each crossing is reported once, also across
/// restarts (the memory is persisted). The first sight of a window never alerts: a fresh
/// install or a new account should not greet the person with a burst of notifications.
#[derive(Debug, Clone, Default, PartialEq)]
pub struct AlertMemory {
    windows: BTreeMap<String, WindowMemory>,
}

fn key(account: &AccountId, group: Option<&str>, minutes: u32) -> String {
    format!("{account}|{}|{minutes}", group.unwrap_or(""))
}

impl AlertMemory {
    pub fn from_entries(entries: impl IntoIterator<Item = WindowMemory>) -> Self {
        let windows = entries
            .into_iter()
            .map(|m| (key(&m.account, m.group.as_deref(), m.minutes), m))
            .collect();
        Self { windows }
    }

    pub fn entries(&self) -> impl Iterator<Item = &WindowMemory> {
        self.windows.values()
    }

    pub fn forget_account(&mut self, account: &AccountId) {
        self.windows.retain(|_, memory| &memory.account != account);
    }

    /// Compares a fresh snapshot with what was seen before and remembers it.
    pub fn observe(
        &mut self,
        account: &AccountId,
        snapshot: &UsageSnapshot,
        thresholds: Thresholds,
        now: Timestamp,
    ) -> Vec<Alert> {
        let mut alerts = Vec::new();
        for window in snapshot.windows.iter().filter(|w| w.is_current(now)) {
            let level = window.level(thresholds);
            let remaining = window.remaining_percent();
            let slot = key(account, window.group.as_deref(), window.minutes);
            if let Some(previous) = self.windows.get(&slot) {
                // The last reading judged by today's thresholds: raising the warning line
                // over a share that didn't move is not a crossing.
                let was = thresholds.level_of(previous.remaining_percent);
                let kind = if level > was {
                    Some(if level == Level::Critical {
                        AlertKind::Critical
                    } else {
                        AlertKind::Warning
                    })
                } else if previous.level > Level::Normal
                    && level == Level::Normal
                    && remaining > previous.remaining_percent
                {
                    // Usage only grows inside a window, so more left means it started over.
                    // Checking that also keeps a mere threshold change from "restoring".
                    Some(AlertKind::Restored)
                } else {
                    None
                };
                if let Some(kind) = kind {
                    alerts.push(alert(account, window, kind));
                }
            }
            self.windows.insert(
                slot,
                WindowMemory {
                    account: account.clone(),
                    minutes: window.minutes,
                    group: window.group.clone(),
                    level,
                    remaining_percent: remaining,
                    resets_at: window.resets_at,
                },
            );
        }
        alerts
    }

    /// Low windows whose reset time has passed: the limit is back even before fresh
    /// numbers arrive. Each is reported once.
    pub fn expire(&mut self, now: Timestamp) -> Vec<Alert> {
        let mut alerts = Vec::new();
        for memory in self.windows.values_mut() {
            let reset_passed = memory.resets_at.is_some_and(|reset| reset <= now);
            if memory.level > Level::Normal && reset_passed {
                alerts.push(Alert {
                    account: memory.account.clone(),
                    kind: AlertKind::Restored,
                    window_minutes: memory.minutes,
                    group: memory.group.clone(),
                    remaining_percent: 100.0,
                    resets_at: memory.resets_at,
                });
                memory.level = Level::Normal;
                memory.remaining_percent = 100.0;
            }
        }
        alerts
    }
}

fn alert(account: &AccountId, window: &UsageWindow, kind: AlertKind) -> Alert {
    Alert {
        account: account.clone(),
        kind,
        window_minutes: window.minutes,
        group: window.group.clone(),
        remaining_percent: window.remaining_percent(),
        resets_at: window.resets_at,
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::SnapshotSource;

    fn id() -> AccountId {
        AccountId::new("codex").unwrap()
    }

    fn snap(used: f64, reset: i64) -> UsageSnapshot {
        UsageSnapshot {
            windows: vec![
                UsageWindow::new(None, 300, used, Some(Timestamp::from_millis(reset))).unwrap(),
            ],
            measured_at: Timestamp::from_millis(0),
            source: SnapshotSource::Live,
            identity: None,
        }
    }

    fn kinds(alerts: &[Alert]) -> Vec<AlertKind> {
        alerts.iter().map(|a| a.kind).collect()
    }

    const T: Thresholds = Thresholds::DEFAULT;
    const NOW: Timestamp = Timestamp::from_millis(0);

    #[test]
    fn moving_a_threshold_over_an_unchanged_share_is_silent() {
        let mut memory = AlertMemory::default();
        // 35% left: normal at the default 30% warning line.
        memory.observe(&id(), &snap(65.0, 1_000), T, NOW);
        let raised = Thresholds::new(40, 10).unwrap();
        assert!(
            memory
                .observe(&id(), &snap(65.0, 1_000), raised, NOW)
                .is_empty()
        );
        // A real crossing of the new line still alerts.
        memory.observe(&id(), &snap(50.0, 2_000), raised, NOW);
        assert_eq!(
            kinds(&memory.observe(&id(), &snap(62.0, 2_000), raised, NOW)),
            [AlertKind::Warning]
        );
    }

    #[test]
    fn first_sight_is_silent() {
        let mut memory = AlertMemory::default();
        assert!(memory.observe(&id(), &snap(95.0, 1_000), T, NOW).is_empty());
    }

    #[test]
    fn each_crossing_alerts_once() {
        let mut memory = AlertMemory::default();
        memory.observe(&id(), &snap(50.0, 1_000), T, NOW);
        assert_eq!(
            kinds(&memory.observe(&id(), &snap(75.0, 1_000), T, NOW)),
            [AlertKind::Warning]
        );
        assert!(memory.observe(&id(), &snap(80.0, 1_000), T, NOW).is_empty());
        assert_eq!(
            kinds(&memory.observe(&id(), &snap(92.0, 1_000), T, NOW)),
            [AlertKind::Critical]
        );
        assert!(memory.observe(&id(), &snap(99.0, 1_000), T, NOW).is_empty());
    }

    #[test]
    fn jump_straight_to_critical_is_one_alert() {
        let mut memory = AlertMemory::default();
        memory.observe(&id(), &snap(10.0, 1_000), T, NOW);
        assert_eq!(
            kinds(&memory.observe(&id(), &snap(95.0, 1_000), T, NOW)),
            [AlertKind::Critical]
        );
    }

    #[test]
    fn new_window_after_low_one_restores() {
        let mut memory = AlertMemory::default();
        memory.observe(&id(), &snap(10.0, 1_000), T, NOW);
        memory.observe(&id(), &snap(95.0, 1_000), T, NOW);
        let later = Timestamp::from_millis(2_000);
        assert_eq!(
            kinds(&memory.observe(&id(), &snap(2.0, 20_000), T, later)),
            [AlertKind::Restored]
        );
    }

    #[test]
    fn reset_time_passing_restores_once() {
        let mut memory = AlertMemory::default();
        memory.observe(&id(), &snap(10.0, 1_000), T, NOW);
        memory.observe(&id(), &snap(95.0, 1_000), T, NOW);
        assert!(memory.expire(Timestamp::from_millis(999)).is_empty());
        assert_eq!(
            kinds(&memory.expire(Timestamp::from_millis(1_000))),
            [AlertKind::Restored]
        );
        assert!(memory.expire(Timestamp::from_millis(5_000)).is_empty());
        // Fresh numbers of the new window afterwards do not restore a second time.
        let later = Timestamp::from_millis(2_000);
        assert!(
            memory
                .observe(&id(), &snap(1.0, 20_000), T, later)
                .is_empty()
        );
    }

    #[test]
    fn loosened_threshold_does_not_restore() {
        let mut memory = AlertMemory::default();
        memory.observe(&id(), &snap(10.0, 1_000), T, NOW);
        memory.observe(&id(), &snap(75.0, 1_000), T, NOW);
        let loose = Thresholds::new(20, 5).unwrap();
        assert!(
            memory
                .observe(&id(), &snap(75.0, 1_000), loose, NOW)
                .is_empty()
        );
    }

    #[test]
    fn survives_persistence_round_trip() {
        let mut memory = AlertMemory::default();
        memory.observe(&id(), &snap(80.0, 1_000), T, NOW);
        let mut restored = AlertMemory::from_entries(memory.entries().cloned());
        assert_eq!(restored, memory);
        assert!(
            restored
                .observe(&id(), &snap(85.0, 1_000), T, NOW)
                .is_empty()
        );
    }

    #[test]
    fn forgets_removed_account() {
        let mut memory = AlertMemory::default();
        memory.observe(&id(), &snap(80.0, 1_000), T, NOW);
        memory.forget_account(&id());
        assert_eq!(memory.entries().count(), 0);
    }
}
