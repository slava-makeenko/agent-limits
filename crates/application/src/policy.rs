use limits_domain::{AccountUsage, ProviderKind, Timestamp, UsageError};

/// Why a refresh was asked for.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum RefreshMode {
    /// The person asked (↻, after signing in): read now.
    Force,
    /// The background timer: read when the provider's interval has passed.
    IfDue,
    /// The panel opened: read when the numbers are older than this, in milliseconds.
    IfOlderThan(i64),
}

/// How often each provider is asked. Every read starts the provider's CLI, so the
/// intervals trade freshness against a short CPU burst; the panel opening refreshes
/// anything older than [`RefreshPolicy::on_open_max_age`] anyway.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct RefreshPolicy {
    pub codex_millis: i64,
    pub claude_millis: i64,
    pub antigravity_millis: i64,
    /// Signed out or CLI missing: nothing changes until the person acts.
    pub idle_millis: i64,
    /// Never start reads of one account closer together than this, unless forced.
    pub min_gap_millis: i64,
    /// Re-ask who is signed in this often (a folder can be signed in again as someone else).
    pub identity_millis: i64,
}

const MINUTE: i64 = 60_000;

impl Default for RefreshPolicy {
    fn default() -> Self {
        Self {
            codex_millis: 2 * MINUTE,
            claude_millis: 5 * MINUTE,
            antigravity_millis: 5 * MINUTE,
            idle_millis: 15 * MINUTE,
            min_gap_millis: 10_000,
            identity_millis: 6 * 60 * MINUTE,
        }
    }
}

impl RefreshPolicy {
    pub fn interval(&self, kind: ProviderKind) -> i64 {
        match kind {
            ProviderKind::Codex => self.codex_millis,
            ProviderKind::Claude => self.claude_millis,
            ProviderKind::Antigravity => self.antigravity_millis,
        }
    }

    /// The panel opening refreshes numbers older than this.
    pub fn on_open_max_age(&self, kind: ProviderKind) -> i64 {
        (self.interval(kind) / 2).max(self.min_gap_millis)
    }

    /// Numbers older than this are dimmed as out of date.
    pub fn stale_after(&self, kind: ProviderKind) -> i64 {
        (self.interval(kind) * 3).max(10 * MINUTE)
    }

    pub fn should_refresh(
        &self,
        kind: ProviderKind,
        usage: Option<&AccountUsage>,
        mode: RefreshMode,
        now: Timestamp,
    ) -> bool {
        let since_attempt = usage
            .and_then(|u| u.last_attempt)
            .map(|attempt| attempt.millis_until(now));
        match mode {
            RefreshMode::Force => true,
            RefreshMode::IfDue => {
                let idle = usage.is_some_and(|u| {
                    matches!(
                        u.error,
                        Some(UsageError::SignedOut | UsageError::NotInstalled)
                    )
                });
                let interval = if idle {
                    self.idle_millis
                } else {
                    self.interval(kind)
                };
                since_attempt.is_none_or(|elapsed| elapsed >= interval)
            }
            RefreshMode::IfOlderThan(max_age) => {
                let gap_ok = since_attempt.is_none_or(|elapsed| elapsed >= self.min_gap_millis);
                let old = usage
                    .and_then(|u| u.snapshot.as_ref())
                    .is_none_or(|s| s.measured_at.millis_until(now) > max_age);
                gap_ok && old
            }
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use limits_domain::{SnapshotSource, UsageSnapshot, UsageWindow};

    fn at(millis: i64) -> Timestamp {
        Timestamp::from_millis(millis)
    }

    fn usage(attempt: i64, measured: i64, error: Option<UsageError>) -> AccountUsage {
        AccountUsage {
            snapshot: Some(UsageSnapshot {
                windows: vec![UsageWindow::new(None, 300, 1.0, None).unwrap()],
                measured_at: at(measured),
                source: SnapshotSource::Live,
                identity: None,
            }),
            error,
            last_attempt: Some(at(attempt)),
        }
    }

    #[test]
    fn never_read_is_always_due() {
        let policy = RefreshPolicy::default();
        assert!(policy.should_refresh(ProviderKind::Codex, None, RefreshMode::IfDue, at(0)));
        assert!(policy.should_refresh(
            ProviderKind::Codex,
            None,
            RefreshMode::IfOlderThan(1),
            at(0)
        ));
    }

    #[test]
    fn timer_waits_for_interval() {
        let policy = RefreshPolicy::default();
        let u = usage(0, 0, None);
        let kind = ProviderKind::Claude;
        assert!(!policy.should_refresh(
            kind,
            Some(&u),
            RefreshMode::IfDue,
            at(policy.claude_millis - 1)
        ));
        assert!(policy.should_refresh(
            kind,
            Some(&u),
            RefreshMode::IfDue,
            at(policy.claude_millis)
        ));
    }

    #[test]
    fn signed_out_accounts_are_polled_rarely() {
        let policy = RefreshPolicy::default();
        let u = usage(0, 0, Some(UsageError::SignedOut));
        let kind = ProviderKind::Codex;
        assert!(!policy.should_refresh(
            kind,
            Some(&u),
            RefreshMode::IfDue,
            at(policy.codex_millis)
        ));
        assert!(policy.should_refresh(kind, Some(&u), RefreshMode::IfDue, at(policy.idle_millis)));
    }

    #[test]
    fn opening_the_panel_respects_min_gap_and_age() {
        let policy = RefreshPolicy::default();
        let u = usage(0, 0, None);
        let kind = ProviderKind::Codex;
        assert!(!policy.should_refresh(kind, Some(&u), RefreshMode::IfOlderThan(1_000), at(5_000)));
        assert!(policy.should_refresh(kind, Some(&u), RefreshMode::IfOlderThan(1_000), at(10_000)));
        assert!(!policy.should_refresh(
            kind,
            Some(&u),
            RefreshMode::IfOlderThan(60_000),
            at(30_000)
        ));
    }

    #[test]
    fn force_ignores_everything() {
        let policy = RefreshPolicy::default();
        let u = usage(0, 0, None);
        assert!(policy.should_refresh(ProviderKind::Codex, Some(&u), RefreshMode::Force, at(1)));
    }
}
