use std::fmt;

use crate::{Level, Thresholds, Timestamp};

/// Length of the short (session) window, in minutes.
pub const FIVE_HOURS: u32 = 300;
/// Length of the weekly window, in minutes.
pub const WEEK: u32 = 10_080;

const DAY: u32 = 1_440;

/// One rate-limit window as the provider reports it.
#[derive(Debug, Clone, PartialEq)]
pub struct UsageWindow {
    /// What the window covers when a provider has several pools: an Antigravity model
    /// group ("Gemini Models") or a scoped Claude weekly limit ("Opus"). `None` for the
    /// account's main pool.
    pub group: Option<String>,
    pub minutes: u32,
    /// Share already used, 0–100.
    pub used_percent: f64,
    /// When the window starts over. Some providers omit it while nothing is used.
    pub resets_at: Option<Timestamp>,
}

impl UsageWindow {
    /// `None` when the report cannot describe a window (zero length, NaN usage).
    pub fn new(
        group: Option<String>,
        minutes: u32,
        used_percent: f64,
        resets_at: Option<Timestamp>,
    ) -> Option<Self> {
        if minutes == 0 || !used_percent.is_finite() {
            return None;
        }
        Some(Self {
            group,
            minutes,
            used_percent: used_percent.clamp(0.0, 100.0),
            resets_at,
        })
    }

    pub fn remaining_percent(&self) -> f64 {
        100.0 - self.used_percent
    }

    /// The numbers still describe the running window: it has not started over since they
    /// were measured. After the reset the old share means nothing.
    pub fn is_current(&self, now: Timestamp) -> bool {
        self.resets_at.is_none_or(|reset| reset > now)
    }

    /// Session-length window (under a day), as opposed to a weekly one.
    pub fn is_short(&self) -> bool {
        self.minutes < DAY
    }

    pub fn level(&self, thresholds: Thresholds) -> Level {
        thresholds.level_of(self.remaining_percent())
    }
}

/// Who a sign-in belongs to, to tell accounts apart. Stays on this machine.
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct AccountIdentity {
    pub email: Option<String>,
    pub plan: Option<String>,
    pub organization: Option<String>,
}

/// Where a snapshot came from.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum SnapshotSource {
    /// Asked the provider just now (through its CLI).
    Live,
    /// Read from what the CLI saved during earlier work (Codex session files).
    History,
}

/// Which window the menu bar shows for an account.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub enum HeadlineRule {
    /// The window with the least left, whatever its length: the one that stops work first.
    #[default]
    Tightest,
    /// The session (5 h) window, as the folded Herdr panel does.
    Short,
}

/// All windows of one account at one moment.
#[derive(Debug, Clone, PartialEq)]
pub struct UsageSnapshot {
    pub windows: Vec<UsageWindow>,
    pub measured_at: Timestamp,
    pub source: SnapshotSource,
    pub identity: Option<AccountIdentity>,
}

impl UsageSnapshot {
    /// The window to sum the account up with, among those still current.
    pub fn headline(&self, now: Timestamp, rule: HeadlineRule) -> Option<&UsageWindow> {
        let tightest = |short_only: bool| {
            self.windows
                .iter()
                .filter(|w| w.is_current(now) && (!short_only || w.is_short()))
                .min_by(|a, b| a.remaining_percent().total_cmp(&b.remaining_percent()))
        };
        match rule {
            HeadlineRule::Tightest => tightest(false),
            HeadlineRule::Short => tightest(true).or_else(|| tightest(false)),
        }
    }
}

/// Why limits could not be read this time.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum UsageError {
    /// The provider's CLI is not installed (or not found).
    NotInstalled,
    /// The CLI is there, but this account is not signed in.
    SignedOut,
    /// Signed in, but the provider reported no subscription limits.
    NoData,
    /// The CLI did not answer in time.
    Timeout,
    /// Anything else; a short technical reason for the tooltip.
    Failed(String),
}

impl fmt::Display for UsageError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::NotInstalled => f.write_str("CLI not installed"),
            Self::SignedOut => f.write_str("not signed in"),
            Self::NoData => f.write_str("no limits reported"),
            Self::Timeout => f.write_str("timed out"),
            Self::Failed(reason) => f.write_str(reason),
        }
    }
}

impl std::error::Error for UsageError {}

/// What is known about one account's limits: the last good snapshot and the outcome of
/// the last attempt. A failed read keeps the old numbers; the UI marks them stale.
#[derive(Debug, Clone, Default, PartialEq)]
pub struct AccountUsage {
    pub snapshot: Option<UsageSnapshot>,
    pub error: Option<UsageError>,
    pub last_attempt: Option<Timestamp>,
}

impl AccountUsage {
    pub fn with_snapshot(snapshot: Option<UsageSnapshot>) -> Self {
        Self {
            snapshot,
            ..Self::default()
        }
    }

    /// Takes the outcome of a read. Returns the snapshot when it replaced the old one.
    pub fn record(
        &mut self,
        attempted_at: Timestamp,
        result: Result<UsageSnapshot, UsageError>,
    ) -> Option<&UsageSnapshot> {
        self.last_attempt = Some(attempted_at);
        let mut fresh = match result {
            Ok(snapshot) if snapshot.windows.is_empty() => {
                self.error = Some(UsageError::NoData);
                return None;
            }
            Ok(snapshot) => snapshot,
            Err(error) => {
                self.error = Some(error);
                return None;
            }
        };
        self.error = None;
        // An older answer (a CLI's history file) never replaces a newer one, unless the kept
        // one is from the future: the clock was set back, and it would block every read.
        let newer = self.snapshot.as_ref().is_none_or(|old| {
            fresh.measured_at >= old.measured_at || old.measured_at > attempted_at
        });
        if !newer {
            return None;
        }
        if fresh.identity.is_none() {
            fresh.identity = self.snapshot.as_ref().and_then(|old| old.identity.clone());
        }
        self.snapshot = Some(fresh);
        self.snapshot.as_ref()
    }

    /// Numbers older than `max_age_millis`, or the last read failed.
    pub fn is_stale(&self, now: Timestamp, max_age_millis: i64) -> bool {
        self.error.is_some()
            || self
                .snapshot
                .as_ref()
                .is_none_or(|s| s.measured_at.millis_until(now) > max_age_millis)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn at(millis: i64) -> Timestamp {
        Timestamp::from_millis(millis)
    }

    #[test]
    fn a_reading_from_the_future_gives_way_after_the_clock_is_set_back() {
        let snapshot = |measured: i64| UsageSnapshot {
            windows: vec![UsageWindow::new(None, 300, 1.0, None).unwrap()],
            measured_at: at(measured),
            source: SnapshotSource::Live,
            identity: None,
        };
        let mut usage = AccountUsage::default();
        assert!(usage.record(at(15_000), Ok(snapshot(15_000))).is_some());
        // An older history answer at the right time is still refused...
        assert!(usage.record(at(16_000), Ok(snapshot(14_000))).is_none());
        // ...but after the clock went back to 13 000, the new reading wins.
        assert!(usage.record(at(13_000), Ok(snapshot(13_000))).is_some());
    }

    fn window(minutes: u32, used: f64, reset: Option<i64>) -> UsageWindow {
        UsageWindow::new(None, minutes, used, reset.map(at)).unwrap()
    }

    fn snapshot(measured: i64, windows: Vec<UsageWindow>) -> UsageSnapshot {
        UsageSnapshot {
            windows,
            measured_at: at(measured),
            source: SnapshotSource::Live,
            identity: None,
        }
    }

    #[test]
    fn clamps_and_rejects_bad_windows() {
        assert_eq!(window(300, 140.0, None).used_percent, 100.0);
        assert_eq!(window(300, -5.0, None).used_percent, 0.0);
        assert!(UsageWindow::new(None, 0, 1.0, None).is_none());
        assert!(UsageWindow::new(None, 300, f64::NAN, None).is_none());
    }

    #[test]
    fn window_expires_at_reset() {
        let w = window(300, 50.0, Some(1_000));
        assert!(w.is_current(at(999)));
        assert!(!w.is_current(at(1_000)));
        assert!(window(300, 50.0, None).is_current(at(i64::MAX)));
    }

    #[test]
    fn headline_picks_tightest_current_window() {
        let s = snapshot(
            0,
            vec![
                window(FIVE_HOURS, 20.0, Some(10_000)),
                window(WEEK, 97.0, Some(20_000)),
            ],
        );
        assert_eq!(
            s.headline(at(0), HeadlineRule::Tightest).unwrap().minutes,
            WEEK
        );
        assert_eq!(
            s.headline(at(0), HeadlineRule::Short).unwrap().minutes,
            FIVE_HOURS
        );
        // After a reset the old share no longer counts.
        assert_eq!(
            s.headline(at(15_000), HeadlineRule::Short).unwrap().minutes,
            WEEK
        );
        assert_eq!(s.headline(at(20_000), HeadlineRule::Tightest), None);
    }

    #[test]
    fn short_rule_falls_back_to_any_window() {
        let s = snapshot(0, vec![window(WEEK, 40.0, None)]);
        assert_eq!(
            s.headline(at(0), HeadlineRule::Short).unwrap().minutes,
            WEEK
        );
    }

    #[test]
    fn failed_read_keeps_old_numbers() {
        let mut usage = AccountUsage::default();
        usage.record(at(1), Ok(snapshot(1, vec![window(300, 10.0, None)])));
        usage.record(at(2), Err(UsageError::Timeout));
        assert_eq!(usage.error, Some(UsageError::Timeout));
        assert_eq!(usage.snapshot.as_ref().unwrap().measured_at, at(1));
        assert!(usage.is_stale(at(2), 1_000_000));
    }

    #[test]
    fn older_snapshot_does_not_replace_newer() {
        let mut usage = AccountUsage::default();
        usage.record(at(5), Ok(snapshot(5, vec![window(300, 10.0, None)])));
        assert!(
            usage
                .record(at(6), Ok(snapshot(3, vec![window(300, 90.0, None)])))
                .is_none()
        );
        assert_eq!(
            usage.snapshot.as_ref().unwrap().windows[0].used_percent,
            10.0
        );
        assert_eq!(usage.error, None);
    }

    #[test]
    fn identity_survives_reads_without_it() {
        let mut usage = AccountUsage::default();
        let mut first = snapshot(1, vec![window(300, 10.0, None)]);
        first.identity = Some(AccountIdentity {
            email: Some("a@b.c".into()),
            ..AccountIdentity::default()
        });
        usage.record(at(1), Ok(first));
        usage.record(at(2), Ok(snapshot(2, vec![window(300, 20.0, None)])));
        let identity = usage.snapshot.as_ref().unwrap().identity.as_ref().unwrap();
        assert_eq!(identity.email.as_deref(), Some("a@b.c"));
    }

    #[test]
    fn empty_report_is_no_data() {
        let mut usage = AccountUsage::default();
        usage.record(at(1), Ok(snapshot(1, vec![])));
        assert_eq!(usage.error, Some(UsageError::NoData));
        assert!(usage.snapshot.is_none());
    }
}
