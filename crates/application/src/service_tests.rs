use std::collections::{HashMap, VecDeque};
use std::path::PathBuf;
use std::sync::atomic::{AtomicI64, AtomicUsize, Ordering};
use std::sync::{Arc, Mutex};

use async_trait::async_trait;
use limits_domain::{
    Account, AccountId, AccountIdentity, Alert, AlertKind, ProviderKind, SnapshotSource, Timestamp,
    UsageError, UsageSnapshot, UsageWindow,
};

use super::*;
use crate::ports::{
    AccountDiscovery, AccountProvisioner, CacheStore, ChangeListener, Clock, ConfigStore,
    DiscoveredAccount, Discovery, Notifier, SignInError, SignInGateway, SignInProgress, StoreError,
    UsageReader,
};
use crate::{AppConfig, CacheData, NotificationPrefs, RefreshMode, RefreshPolicy, Settings};

// ---- Fakes ----

#[derive(Default)]
struct FakeClock(AtomicI64);

impl FakeClock {
    fn advance(&self, millis: i64) {
        self.0.fetch_add(millis, Ordering::SeqCst);
    }
}

impl Clock for FakeClock {
    fn now(&self) -> Timestamp {
        Timestamp::from_millis(self.0.load(Ordering::SeqCst))
    }
}

/// Answers with queued results (or the last one again); counts calls.
struct FakeReader {
    clock: Arc<FakeClock>,
    used: Mutex<VecDeque<Result<f64, UsageError>>>,
    calls: AtomicUsize,
    identity_calls: AtomicUsize,
}

impl FakeReader {
    fn new(clock: Arc<FakeClock>, used: Vec<Result<f64, UsageError>>) -> Arc<Self> {
        Arc::new(Self {
            clock,
            used: Mutex::new(used.into()),
            calls: AtomicUsize::new(0),
            identity_calls: AtomicUsize::new(0),
        })
    }
}

#[async_trait]
impl UsageReader for FakeReader {
    async fn read(&self, _: &Account, with_identity: bool) -> Result<UsageSnapshot, UsageError> {
        self.calls.fetch_add(1, Ordering::SeqCst);
        if with_identity {
            self.identity_calls.fetch_add(1, Ordering::SeqCst);
        }
        // Give a concurrent refresh the chance to run into the "refreshing" mark.
        tokio::task::yield_now().await;
        let next = {
            let mut queue = self.used.lock().unwrap();
            if queue.len() > 1 {
                queue.pop_front()
            } else {
                queue.front().cloned()
            }
        };
        let used = next.unwrap_or(Ok(0.0))?;
        Ok(UsageSnapshot {
            windows: vec![
                UsageWindow::new(None, 300, used, Some(Timestamp::from_millis(10_000_000)))
                    .unwrap(),
            ],
            measured_at: self.clock.now(),
            source: SnapshotSource::Live,
            identity: with_identity.then(|| AccountIdentity {
                email: Some("me@example.com".into()),
                ..AccountIdentity::default()
            }),
        })
    }
}

#[derive(Default)]
struct MemoryConfig {
    saved: Mutex<Option<AppConfig>>,
    saves: AtomicUsize,
}

impl ConfigStore for MemoryConfig {
    fn load(&self) -> Result<Option<AppConfig>, StoreError> {
        Ok(self.saved.lock().unwrap().clone())
    }
    fn save(&self, config: &AppConfig) -> Result<(), StoreError> {
        self.saves.fetch_add(1, Ordering::SeqCst);
        *self.saved.lock().unwrap() = Some(config.clone());
        Ok(())
    }
}

#[derive(Default)]
struct MemoryCache(Mutex<CacheData>);

impl CacheStore for MemoryCache {
    fn load(&self) -> CacheData {
        self.0.lock().unwrap().clone()
    }
    fn save(&self, cache: &CacheData) -> Result<(), StoreError> {
        *self.0.lock().unwrap() = cache.clone();
        Ok(())
    }
}

#[derive(Default)]
struct RecordingNotifier(Mutex<Vec<AlertKind>>);

impl Notifier for RecordingNotifier {
    fn notify(&self, alert: &Alert, _: &Account) {
        self.0.lock().unwrap().push(alert.kind);
    }
}

#[derive(Default)]
struct CountingListener(AtomicUsize);

impl ChangeListener for CountingListener {
    fn changed(&self) {
        self.0.fetch_add(1, Ordering::SeqCst);
    }
}

struct FakeDiscovery(Discovery);

#[async_trait]
impl AccountDiscovery for FakeDiscovery {
    async fn discover(&self) -> Discovery {
        self.0.clone()
    }
}

struct FakeProvisioner;

impl AccountProvisioner for FakeProvisioner {
    fn provision(&self, kind: ProviderKind, id: &AccountId) -> Result<PathBuf, StoreError> {
        Ok(PathBuf::from(format!(
            "/home/me/.{}-accounts/{id}",
            kind.slug()
        )))
    }
}

/// Succeeds at once, or never finishes (to test cancelling).
struct FakeSignIn {
    hang: bool,
}

#[async_trait]
impl SignInGateway for FakeSignIn {
    async fn sign_in(
        &self,
        _: &Account,
        progress: &(dyn Fn(SignInProgress) + Send + Sync),
    ) -> Result<(), SignInError> {
        progress(SignInProgress::Url("https://example.com/login".into()));
        if self.hang {
            futures::future::pending::<()>().await;
        }
        Ok(())
    }
}

struct Harness {
    service: Arc<LimitsService>,
    clock: Arc<FakeClock>,
    reader: Arc<FakeReader>,
    config: Arc<MemoryConfig>,
    cache: Arc<MemoryCache>,
    notifier: Arc<RecordingNotifier>,
}

fn harness_with(
    used: Vec<Result<f64, UsageError>>,
    config: Arc<MemoryConfig>,
    cache: Arc<MemoryCache>,
    hang_sign_in: bool,
) -> Harness {
    let clock = Arc::new(FakeClock::default());
    clock.advance(1_000_000);
    let reader = FakeReader::new(clock.clone(), used);
    let notifier = Arc::new(RecordingNotifier::default());
    let mut readers: HashMap<ProviderKind, Arc<dyn UsageReader>> = HashMap::new();
    for kind in ProviderKind::ALL {
        readers.insert(kind, reader.clone());
    }
    let discovery = Discovery {
        providers: vec![],
        accounts: vec![DiscoveredAccount {
            kind: ProviderKind::Codex,
            home: None,
            suggested_label: None,
            signed_in: true,
            email: None,
            already_added: false,
        }],
    };
    let service = Arc::new(LimitsService::new(Deps {
        readers,
        config: config.clone(),
        cache: cache.clone(),
        clock: clock.clone(),
        notifier: notifier.clone(),
        listener: Arc::new(CountingListener::default()),
        discovery: Arc::new(FakeDiscovery(discovery)),
        provisioner: Arc::new(FakeProvisioner),
        sign_in: Arc::new(FakeSignIn { hang: hang_sign_in }),
        policy: RefreshPolicy::default(),
    }));
    Harness {
        service,
        clock,
        reader,
        config,
        cache,
        notifier,
    }
}

fn harness(used: Vec<Result<f64, UsageError>>) -> Harness {
    harness_with(used, Arc::default(), Arc::default(), false)
}

fn codex_default() -> ImportRequest {
    ImportRequest {
        kind: ProviderKind::Codex,
        home: None,
        label: Some("Work".into()),
    }
}

fn id(value: &str) -> AccountId {
    AccountId::new(value).unwrap()
}

// ---- Tests ----

#[tokio::test]
async fn first_run_then_import_persists_accounts() {
    let h = harness(vec![Ok(10.0)]);
    assert!(h.service.is_first_run());
    let added = h
        .service
        .import(vec![codex_default(), codex_default()])
        .unwrap();
    assert_eq!(added, vec![id("codex")], "the duplicate is skipped");
    let saved = h.config.saved.lock().unwrap().clone().unwrap();
    assert_eq!(saved.accounts[0].display_label(), "Work");
}

#[tokio::test]
async fn folder_name_becomes_the_id() {
    let h = harness(vec![]);
    let added = h
        .service
        .import(vec![ImportRequest {
            kind: ProviderKind::Codex,
            home: Some("/home/me/.codex-accounts/codex-mwoss9s0".into()),
            label: None,
        }])
        .unwrap();
    assert_eq!(added, vec![id("codex-mwoss9s0")]);
}

#[tokio::test]
async fn refresh_records_and_respects_interval() {
    let h = harness(vec![Ok(10.0)]);
    h.service.import(vec![codex_default()]).unwrap();
    h.service.refresh(&id("codex"), RefreshMode::IfDue).await;
    h.service.refresh(&id("codex"), RefreshMode::IfDue).await;
    assert_eq!(h.reader.calls.load(Ordering::SeqCst), 1);
    let entry = &h.service.entries()[0];
    assert_eq!(
        entry.usage.snapshot.as_ref().unwrap().windows[0].used_percent,
        10.0
    );
    assert!(!entry.refreshing && !entry.stale);
    assert_eq!(
        h.cache.0.lock().unwrap().snapshots.len(),
        1,
        "numbers are cached"
    );
}

#[tokio::test]
async fn concurrent_refreshes_of_one_account_read_once() {
    let h = harness(vec![Ok(10.0)]);
    h.service.import(vec![codex_default()]).unwrap();
    let codex = id("codex");
    futures::join!(
        h.service.refresh(&codex, RefreshMode::Force),
        h.service.refresh(&codex, RefreshMode::Force),
    );
    assert_eq!(h.reader.calls.load(Ordering::SeqCst), 1);
    assert!(!h.service.entries()[0].refreshing);
}

#[tokio::test]
async fn crossing_a_threshold_notifies_once() {
    let h = harness(vec![Ok(50.0), Ok(75.0), Ok(80.0)]);
    h.service.import(vec![codex_default()]).unwrap();
    for _ in 0..3 {
        h.service.refresh(&id("codex"), RefreshMode::Force).await;
    }
    assert_eq!(*h.notifier.0.lock().unwrap(), vec![AlertKind::Warning]);
}

#[tokio::test]
async fn disabled_notifications_stay_silent() {
    let h = harness(vec![Ok(50.0), Ok(95.0)]);
    h.service.import(vec![codex_default()]).unwrap();
    let settings = Settings {
        notifications: NotificationPrefs {
            enabled: false,
            ..NotificationPrefs::default()
        },
        ..h.service.settings()
    };
    h.service.update_settings(settings).unwrap();
    for _ in 0..2 {
        h.service.refresh(&id("codex"), RefreshMode::Force).await;
    }
    assert!(h.notifier.0.lock().unwrap().is_empty());
}

#[tokio::test]
async fn reset_time_passing_notifies_restored() {
    let h = harness(vec![Ok(50.0), Ok(95.0)]);
    h.service.import(vec![codex_default()]).unwrap();
    for _ in 0..2 {
        h.service.refresh(&id("codex"), RefreshMode::Force).await;
    }
    h.clock.advance(10_000_000); // past the window's reset
    h.service.tick().await;
    let kinds = h.notifier.0.lock().unwrap().clone();
    assert_eq!(kinds, vec![AlertKind::Critical, AlertKind::Restored]);
}

#[tokio::test]
async fn failed_read_keeps_numbers_and_marks_stale() {
    let h = harness(vec![Ok(10.0), Err(UsageError::Timeout)]);
    h.service.import(vec![codex_default()]).unwrap();
    h.service.refresh(&id("codex"), RefreshMode::Force).await;
    h.service.refresh(&id("codex"), RefreshMode::Force).await;
    let entry = &h.service.entries()[0];
    assert_eq!(entry.usage.error, Some(UsageError::Timeout));
    assert!(entry.usage.snapshot.is_some());
    assert!(entry.stale);
}

#[tokio::test]
async fn identity_is_asked_for_rarely() {
    let h = harness(vec![Ok(10.0)]);
    h.service.import(vec![codex_default()]).unwrap();
    h.service.refresh(&id("codex"), RefreshMode::Force).await;
    h.service.refresh(&id("codex"), RefreshMode::Force).await;
    assert_eq!(h.reader.identity_calls.load(Ordering::SeqCst), 1);
    h.clock.advance(RefreshPolicy::default().identity_millis);
    h.service.refresh(&id("codex"), RefreshMode::Force).await;
    assert_eq!(h.reader.identity_calls.load(Ordering::SeqCst), 2);
    let entry = &h.service.entries()[0];
    assert!(entry.usage.snapshot.as_ref().unwrap().identity.is_some());
}

#[tokio::test]
async fn disabled_accounts_are_not_read() {
    let h = harness(vec![Ok(10.0)]);
    h.service.import(vec![codex_default()]).unwrap();
    h.service
        .update_account(
            &id("codex"),
            AccountPatch {
                enabled: Some(false),
                in_tray: None,
            },
        )
        .unwrap();
    h.service.tick().await;
    assert_eq!(h.reader.calls.load(Ordering::SeqCst), 0);
}

#[tokio::test]
async fn removing_forgets_numbers() {
    let h = harness(vec![Ok(10.0)]);
    h.service.import(vec![codex_default()]).unwrap();
    h.service.refresh(&id("codex"), RefreshMode::Force).await;
    h.service.remove(&id("codex")).unwrap();
    assert!(h.service.entries().is_empty());
    assert!(h.cache.0.lock().unwrap().snapshots.is_empty());
    assert!(matches!(
        h.service.remove(&id("codex")),
        Err(ServiceError::UnknownAccount(_))
    ));
}

#[tokio::test]
async fn antigravity_has_one_account() {
    let h = harness(vec![]);
    let first = h
        .service
        .create_account(ProviderKind::Antigravity, None)
        .unwrap();
    assert_eq!(first, id("antigravity"));
    assert_eq!(
        h.service.create_account(ProviderKind::Antigravity, None),
        Err(ServiceError::SingleAccountOnly(ProviderKind::Antigravity))
    );
}

#[tokio::test]
async fn new_codex_account_gets_its_own_folder() {
    let h = harness(vec![]);
    let created = h
        .service
        .create_account(ProviderKind::Codex, Some(" Personal "))
        .unwrap();
    assert!(created.as_str().starts_with("codex-"));
    let entry = &h.service.entries()[0];
    assert_eq!(entry.account.display_label(), "Personal");
    assert!(
        entry
            .account
            .home
            .as_ref()
            .unwrap()
            .ends_with(created.as_str())
    );
}

#[tokio::test]
async fn reorder_needs_every_account_once() {
    let h = harness(vec![]);
    h.service.import(vec![codex_default()]).unwrap();
    let claude = h
        .service
        .create_account(ProviderKind::Claude, None)
        .unwrap();
    assert_eq!(
        h.service.reorder(std::slice::from_ref(&claude)),
        Err(ServiceError::InvalidOrder)
    );
    assert_eq!(
        h.service.reorder(&[claude.clone(), claude.clone()]),
        Err(ServiceError::InvalidOrder)
    );
    h.service.reorder(&[claude.clone(), id("codex")]).unwrap();
    assert_eq!(h.service.entries()[0].account.id, claude);
}

#[tokio::test]
async fn sign_in_reads_limits_afterwards() {
    let h = harness(vec![Ok(42.0)]);
    let created = h.service.create_account(ProviderKind::Codex, None).unwrap();
    let urls = Mutex::new(Vec::new());
    let record = |p: SignInProgress| {
        let SignInProgress::Url(url) = p;
        urls.lock().unwrap().push(url);
    };
    h.service.sign_in(&created, &record).await.unwrap();
    assert_eq!(urls.lock().unwrap().len(), 1);
    let entry = &h.service.entries()[0];
    assert!(!entry.signing_in);
    assert_eq!(
        entry.usage.snapshot.as_ref().unwrap().windows[0].used_percent,
        42.0
    );
}

#[tokio::test]
async fn cancelled_sign_in_reports_cancelled() {
    let h = harness_with(vec![], Arc::default(), Arc::default(), true);
    let created = h
        .service
        .create_account(ProviderKind::Claude, None)
        .unwrap();
    let service = h.service.clone();
    let target = created.clone();
    let task = tokio::spawn(async move { service.sign_in(&target, &|_| {}).await });
    while !h.service.entries()[0].signing_in {
        tokio::task::yield_now().await;
    }
    h.service.cancel_sign_in(&created);
    assert_eq!(task.await.unwrap(), Err(SignInError::Cancelled));
    assert!(!h.service.entries()[0].signing_in);
}

#[tokio::test]
async fn restart_restores_accounts_numbers_and_onboarding() {
    let config = Arc::new(MemoryConfig::default());
    let cache = Arc::new(MemoryCache::default());
    {
        let h = harness_with(vec![Ok(33.0)], config.clone(), cache.clone(), false);
        h.service.import(vec![codex_default()]).unwrap();
        h.service.refresh(&id("codex"), RefreshMode::Force).await;
        h.service.complete_onboarding().unwrap();
    }
    let h = harness_with(vec![], config, cache, false);
    assert!(!h.service.is_first_run());
    assert!(h.service.settings().onboarding_completed);
    let entry = &h.service.entries()[0];
    assert_eq!(
        entry.usage.snapshot.as_ref().unwrap().windows[0].used_percent,
        33.0
    );
}

#[tokio::test]
async fn settings_form_cannot_undo_onboarding() {
    let h = harness(vec![]);
    h.service.complete_onboarding().unwrap();
    h.service.update_settings(Settings::default()).unwrap();
    assert!(h.service.settings().onboarding_completed);
}

#[tokio::test]
async fn discovery_marks_watched_accounts() {
    let h = harness(vec![]);
    assert!(!h.service.discover().await.accounts[0].already_added);
    h.service.import(vec![codex_default()]).unwrap();
    assert!(h.service.discover().await.accounts[0].already_added);
    assert!(h.config.saves.load(Ordering::SeqCst) >= 1);
}

#[tokio::test]
async fn a_read_started_before_a_sign_in_is_read_again() {
    // The first read answers for the state before the sign-in; the second for after it.
    let h = harness(vec![Ok(10.0), Ok(42.0)]);
    let created = h.service.create_account(ProviderKind::Codex, None).unwrap();
    let (_, signed) = futures::join!(
        h.service.refresh(&created, RefreshMode::Force),
        h.service.sign_in(&created, &|_| {}),
    );
    signed.unwrap();
    assert_eq!(h.reader.calls.load(Ordering::SeqCst), 2);
    let entry = &h.service.entries()[0];
    assert!(!entry.refreshing);
    assert_eq!(
        entry.usage.snapshot.as_ref().unwrap().windows[0].used_percent,
        42.0
    );
}

#[tokio::test]
async fn an_older_cache_snapshot_never_overwrites_a_newer_one() {
    let h = harness(vec![Ok(10.0)]);
    let newer = CacheData {
        snapshots: Vec::new(),
        alerts: AlertMemory::default(),
    };
    let mut older = newer.clone();
    older.snapshots.push((
        id("codex"),
        UsageSnapshot {
            windows: Vec::new(),
            measured_at: Timestamp::from_millis(1),
            source: SnapshotSource::Live,
            identity: None,
        },
    ));
    h.service.save_cache(&(2, newer));
    h.service.save_cache(&(1, older));
    assert!(h.cache.0.lock().unwrap().snapshots.is_empty());
}

#[tokio::test]
async fn a_long_taken_name_still_gets_an_id() {
    let h = harness(vec![]);
    let name = "a".repeat(64);
    let request = |kind| ImportRequest {
        kind,
        home: Some(PathBuf::from(format!("/tmp/{name}"))),
        label: None,
    };
    let added = h
        .service
        .import(vec![
            request(ProviderKind::Codex),
            request(ProviderKind::Claude),
        ])
        .unwrap();
    assert_eq!(added.len(), 2);
    assert_eq!(added[1].as_str(), format!("{}-2", "a".repeat(62)));
}

#[tokio::test]
async fn a_switched_off_account_sends_no_alerts() {
    let h = harness(vec![Ok(95.0)]);
    h.service.import(vec![codex_default()]).unwrap();
    let codex = id("codex");
    h.service.refresh(&codex, RefreshMode::Force).await;
    let alerts = h.notifier.0.lock().unwrap().len();
    h.service
        .update_account(
            &codex,
            AccountPatch {
                enabled: Some(false),
                in_tray: None,
            },
        )
        .unwrap();
    h.clock.advance(10_000_000);
    h.service.tick().await;
    assert_eq!(h.notifier.0.lock().unwrap().len(), alerts);
}

/// A config file that could be neither read nor moved aside.
struct StuckConfig;

impl ConfigStore for StuckConfig {
    fn load(&self) -> Result<Option<AppConfig>, StoreError> {
        Err(StoreError("permission denied".into()))
    }
    fn save(&self, _: &AppConfig) -> Result<(), StoreError> {
        panic!("must not save over a config it could not read");
    }
}

#[tokio::test]
async fn an_unreadable_config_is_never_saved_over() {
    let h = harness(vec![]);
    let service = LimitsService::new(Deps {
        config: Arc::new(StuckConfig),
        ..h.service.deps.clone()
    });
    assert!(service.import(vec![codex_default()]).is_err());
    // Refused before the state changed: nothing to show that would vanish on restart.
    assert!(service.entries().is_empty());
}
