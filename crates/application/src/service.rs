use std::collections::{HashMap, HashSet};
use std::fmt;
use std::path::PathBuf;
use std::sync::{Arc, Mutex, MutexGuard};

use futures::future::{AbortHandle, Abortable, join_all};
use limits_domain::{
    Account, AccountId, AccountUsage, Alert, AlertMemory, ProviderKind, Timestamp, UsageError,
    normalize_label,
};

use crate::ports::{
    AccountDiscovery, AccountProvisioner, CacheStore, ChangeListener, Clock, ConfigStore,
    Discovery, Notifier, SignInError, SignInGateway, SignInProgress, UsageReader,
};
use crate::{AppConfig, CacheData, RefreshMode, RefreshPolicy, Settings};

/// The adapters the service works with.
#[derive(Clone)]
pub struct Deps {
    pub readers: HashMap<ProviderKind, Arc<dyn UsageReader>>,
    pub config: Arc<dyn ConfigStore>,
    pub cache: Arc<dyn CacheStore>,
    pub clock: Arc<dyn Clock>,
    pub notifier: Arc<dyn Notifier>,
    pub listener: Arc<dyn ChangeListener>,
    pub discovery: Arc<dyn AccountDiscovery>,
    pub provisioner: Arc<dyn AccountProvisioner>,
    pub sign_in: Arc<dyn SignInGateway>,
    pub policy: RefreshPolicy,
}

/// One account as the presentation shows it.
#[derive(Debug, Clone, PartialEq)]
pub struct AccountEntry {
    pub account: Account,
    pub usage: AccountUsage,
    pub refreshing: bool,
    pub signing_in: bool,
    /// The shown numbers are old or the last read failed.
    pub stale: bool,
}

/// A found sign-in the person chose to watch.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ImportRequest {
    pub kind: ProviderKind,
    pub home: Option<PathBuf>,
    pub label: Option<String>,
}

#[derive(Debug, Clone, Copy, Default, PartialEq, Eq)]
pub struct AccountPatch {
    pub enabled: Option<bool>,
    pub in_tray: Option<bool>,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum ServiceError {
    UnknownAccount(AccountId),
    SingleAccountOnly(ProviderKind),
    InvalidOrder,
    Store(String),
}

impl fmt::Display for ServiceError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::UnknownAccount(id) => write!(f, "unknown account {id}"),
            Self::SingleAccountOnly(kind) => {
                write!(
                    f,
                    "{} supports one account per computer",
                    kind.display_name()
                )
            }
            Self::InvalidOrder => f.write_str("the new order must list every account once"),
            Self::Store(reason) => write!(f, "could not save: {reason}"),
        }
    }
}

impl std::error::Error for ServiceError {}

struct State {
    config: AppConfig,
    usage: HashMap<AccountId, AccountUsage>,
    refreshing: HashSet<AccountId>,
    identity_checked: HashMap<AccountId, Timestamp>,
    alerts: AlertMemory,
    /// Running sign-ins with the generation that started them.
    sign_ins: HashMap<AccountId, (u64, AbortHandle)>,
    next_sign_in: u64,
    /// Accounts whose running read started before something that makes its answer wrong
    /// (a sign-in that just succeeded, the account removed and added again): the answer
    /// is dropped and the account read again.
    outdated: HashSet<AccountId>,
    /// Numbers each cache snapshot, so an older one never overwrites a newer one.
    cache_revision: u64,
}

impl State {
    fn account(&self, id: &AccountId) -> Option<&Account> {
        self.config.accounts.iter().find(|a| &a.id == id)
    }

    fn account_mut(&mut self, id: &AccountId) -> Result<&mut Account, ServiceError> {
        self.config
            .accounts
            .iter_mut()
            .find(|a| &a.id == id)
            .ok_or_else(|| ServiceError::UnknownAccount(id.clone()))
    }

    /// What the cache file should hold now, numbered (see `LimitsService::save_cache`).
    fn cache(&mut self) -> (u64, CacheData) {
        self.cache_revision += 1;
        let snapshots = self
            .config
            .accounts
            .iter()
            .filter_map(|a| {
                let snapshot = self.usage.get(&a.id)?.snapshot.clone()?;
                Some((a.id.clone(), snapshot))
            })
            .collect();
        (
            self.cache_revision,
            CacheData {
                snapshots,
                alerts: self.alerts.clone(),
            },
        )
    }

    fn unused_id(&self, base: &str) -> AccountId {
        let taken = |candidate: &str| {
            self.config
                .accounts
                .iter()
                .any(|a| a.id.as_str() == candidate)
        };
        let mut candidate = base.to_owned();
        let mut n = 2u32;
        while taken(&candidate) || AccountId::new(candidate.clone()).is_err() {
            // Shorten the base so the suffix still fits the 64-character limit.
            let suffix = format!("-{n}");
            let room = 64usize.saturating_sub(suffix.len());
            let stem: String = base.chars().take(room).collect();
            let stem = if stem.is_empty() {
                "account".to_owned()
            } else {
                stem
            };
            candidate = format!("{stem}{suffix}");
            n += 1;
        }
        AccountId::new(candidate).expect("checked above")
    }
}

/// Clears the "refreshing" mark however a read ends (finished, failed, cancelled, panicked).
/// Takes the "refreshing" mark off if the read is dropped half-way. Disarmed once the read
/// clears the mark itself: a later read of the same account may own it by then.
struct RefreshMark<'a> {
    service: &'a LimitsService,
    id: AccountId,
    armed: bool,
}

impl Drop for RefreshMark<'_> {
    fn drop(&mut self) {
        if self.armed {
            self.service.lock().refreshing.remove(&self.id);
        }
    }
}

/// Use cases of the app, behind one facade: keeps the accounts, their last numbers and
/// the alert memory; reads limits when due; persists every change.
pub struct LimitsService {
    deps: Deps,
    state: Mutex<State>,
    first_run: bool,
    /// Held while the cache file is written; the revision last written.
    cache_writer: Mutex<u64>,
    /// The config file could not be read or moved aside: changes are refused.
    config_blocked: bool,
}

fn base36(mut value: u64) -> String {
    const DIGITS: &[u8; 36] = b"0123456789abcdefghijklmnopqrstuvwxyz";
    let mut out = Vec::new();
    loop {
        out.push(DIGITS[(value % 36) as usize]);
        value /= 36;
        if value == 0 {
            break;
        }
    }
    out.reverse();
    String::from_utf8(out).expect("ascii digits")
}

impl LimitsService {
    pub fn new(deps: Deps) -> Self {
        let loaded = deps.config.load();
        // A config that could neither be read nor moved aside must not be saved over.
        let config_blocked = loaded.is_err();
        let (config, first_run) = match loaded {
            Ok(Some(config)) => (config, false),
            Ok(None) => (AppConfig::default(), true),
            Err(error) => {
                log::error!("config unreadable and not moved aside; not saving over it: {error}");
                (AppConfig::default(), true)
            }
        };
        let cache = deps.cache.load();
        let known: HashSet<&AccountId> = config.accounts.iter().map(|a| &a.id).collect();
        let usage = cache
            .snapshots
            .into_iter()
            .filter(|(id, _)| known.contains(id))
            .map(|(id, snapshot)| (id, AccountUsage::with_snapshot(Some(snapshot))))
            .collect();
        let state = State {
            config,
            usage,
            refreshing: HashSet::new(),
            identity_checked: HashMap::new(),
            alerts: cache.alerts,
            sign_ins: HashMap::new(),
            next_sign_in: 0,
            outdated: HashSet::new(),
            cache_revision: 0,
        };
        Self {
            deps,
            state: Mutex::new(state),
            first_run,
            cache_writer: Mutex::new(0),
            config_blocked,
        }
    }

    fn lock(&self) -> MutexGuard<'_, State> {
        // A panic elsewhere must not take the whole app down with a poisoned lock.
        self.state
            .lock()
            .unwrap_or_else(|poisoned| poisoned.into_inner())
    }

    fn changed(&self) {
        self.deps.listener.changed();
    }

    /// Every use case that changes the config asks first, before touching the state: with
    /// the file unreadable, a change would live in memory only and be lost on restart.
    fn writable(&self) -> Result<(), ServiceError> {
        if self.config_blocked {
            return Err(ServiceError::Store(
                "the settings file could not be read; restart the app after fixing it".into(),
            ));
        }
        Ok(())
    }

    fn save_config(&self, state: &State) -> Result<(), ServiceError> {
        self.writable()?;
        self.deps
            .config
            .save(&state.config)
            .map_err(|e| ServiceError::Store(e.0))
    }

    /// Writes a cache snapshot taken under the state lock. One writer at a time (they share
    /// a temporary file), and a snapshot older than the last written one is skipped: two
    /// reads finishing together must not leave the older numbers on disk.
    fn save_cache(&self, (revision, cache): &(u64, CacheData)) {
        let mut written = self.cache_writer.lock().unwrap_or_else(|p| p.into_inner());
        if *revision <= *written {
            return;
        }
        *written = *revision;
        if let Err(error) = self.deps.cache.save(cache) {
            log::warn!("cache not saved: {error}");
        }
    }

    fn notify(&self, alerts: &[Alert]) {
        if alerts.is_empty() {
            return;
        }
        let state = self.lock();
        let prefs = state.config.settings.notifications;
        let accounts: Vec<(Alert, Account)> = alerts
            .iter()
            .filter(|alert| prefs.allows(alert.kind))
            // Not for an account switched off since the alert was due.
            .filter_map(|alert| {
                let account = state.account(&alert.account).filter(|a| a.enabled)?;
                Some((alert.clone(), account.clone()))
            })
            .collect();
        drop(state);
        for (alert, account) in &accounts {
            self.deps.notifier.notify(alert, account);
        }
    }

    // ---- Reading ----

    /// True when no configuration existed: the onboarding should run.
    pub fn is_first_run(&self) -> bool {
        self.first_run
    }

    pub fn settings(&self) -> Settings {
        self.lock().config.settings.clone()
    }

    pub fn entries(&self) -> Vec<AccountEntry> {
        let now = self.deps.clock.now();
        let state = self.lock();
        state
            .config
            .accounts
            .iter()
            .map(|account| {
                let usage = state.usage.get(&account.id).cloned().unwrap_or_default();
                let stale = usage.snapshot.is_some()
                    && usage.is_stale(now, self.deps.policy.stale_after(account.kind));
                AccountEntry {
                    refreshing: state.refreshing.contains(&account.id),
                    signing_in: state.sign_ins.contains_key(&account.id),
                    stale,
                    usage,
                    account: account.clone(),
                }
            })
            .collect()
    }

    /// Reads one account's limits if `mode` says it is time.
    pub async fn refresh(&self, id: &AccountId, mode: RefreshMode) {
        let now = self.deps.clock.now();
        let (account, with_identity) = {
            let mut state = self.lock();
            let Some(account) = state.account(id).filter(|a| a.enabled).cloned() else {
                return;
            };
            if state.refreshing.contains(id)
                || !self
                    .deps
                    .policy
                    .should_refresh(account.kind, state.usage.get(id), mode, now)
            {
                return;
            }
            let with_identity = state.identity_checked.get(id).is_none_or(|at| {
                // In the future: the clock was set back; ask again rather than wait.
                let elapsed = at.millis_until(now);
                elapsed < 0 || elapsed >= self.deps.policy.identity_millis
            });
            state.refreshing.insert(id.clone());
            (account, with_identity)
        };
        let mut mark = RefreshMark {
            service: self,
            id: id.clone(),
            armed: true,
        };
        self.changed();

        let result = match self.deps.readers.get(&account.kind) {
            Some(reader) => reader.read(&account, with_identity).await,
            None => Err(UsageError::Failed("no reader for this provider".into())),
        };

        let finished = self.deps.clock.now();
        // `None`: the answer is dropped (decided under the lock, acted on after it).
        let recorded = 'record: {
            let mut state = self.lock();
            state.refreshing.remove(id);
            mark.armed = false;
            // Removed while reading: drop the result instead of bringing the account back.
            if state.account(id).is_none() {
                state.outdated.remove(id);
                break 'record None;
            }
            // Started before a sign-in or a re-add: the answer describes the old state.
            if state.outdated.remove(id) {
                break 'record Some(None);
            }
            if with_identity && result.as_ref().is_ok_and(|s| s.identity.is_some()) {
                state.identity_checked.insert(id.clone(), finished);
            }
            let thresholds = state.config.settings.thresholds;
            let replaced = state
                .usage
                .entry(id.clone())
                .or_default()
                .record(finished, result)
                .cloned();
            let alerts = match replaced {
                Some(snapshot) => state.alerts.observe(id, &snapshot, thresholds, finished),
                None => Vec::new(),
            };
            Some(Some((alerts, state.cache())))
        };
        match recorded {
            Some(Some((alerts, cache))) => {
                self.save_cache(&cache);
                self.notify(&alerts);
                self.changed();
            }
            Some(None) => {
                drop(mark);
                // The spinner goes even if the account can't be read again (switched off).
                self.changed();
                Box::pin(self.refresh(id, RefreshMode::Force)).await;
            }
            None => self.changed(),
        }
    }

    /// Reads every enabled account, in parallel, each if `mode` says so.
    pub async fn refresh_all(&self, mode: RefreshMode) {
        let ids: Vec<AccountId> = {
            let state = self.lock();
            state
                .config
                .accounts
                .iter()
                .filter(|a| a.enabled)
                .map(|a| a.id.clone())
                .collect()
        };
        join_all(ids.iter().map(|id| self.refresh(id, mode))).await;
    }

    /// The panel became visible: refresh what is not fresh.
    pub async fn panel_opened(&self) {
        let accounts: Vec<(AccountId, ProviderKind)> = {
            let state = self.lock();
            state
                .config
                .accounts
                .iter()
                .filter(|a| a.enabled)
                .map(|a| (a.id.clone(), a.kind))
                .collect()
        };
        let policy = &self.deps.policy;
        join_all(accounts.iter().map(|(id, kind)| {
            self.refresh(id, RefreshMode::IfOlderThan(policy.on_open_max_age(*kind)))
        }))
        .await;
    }

    /// The background heartbeat: limits whose reset time passed, then due reads.
    pub async fn tick(&self) {
        let now = self.deps.clock.now();
        let (alerts, cache) = {
            let mut state = self.lock();
            let alerts = state.alerts.expire(now);
            let cache = (!alerts.is_empty()).then(|| state.cache());
            (alerts, cache)
        };
        if let Some(cache) = cache {
            self.save_cache(&cache);
            self.notify(&alerts);
            self.changed();
        }
        self.refresh_all(RefreshMode::IfDue).await;
    }

    // ---- Accounts ----

    pub async fn discover(&self) -> Discovery {
        let mut discovery = self.deps.discovery.discover().await;
        let state = self.lock();
        for found in &mut discovery.accounts {
            found.already_added = state
                .config
                .accounts
                .iter()
                .any(|a| a.kind == found.kind && a.home == found.home);
        }
        discovery
    }

    /// Starts watching sign-ins found on this computer. Already watched ones are skipped.
    pub fn import(&self, requests: Vec<ImportRequest>) -> Result<Vec<AccountId>, ServiceError> {
        self.writable()?;
        let mut state = self.lock();
        let mut added = Vec::new();
        for request in requests {
            let exists = |state: &State| {
                state
                    .config
                    .accounts
                    .iter()
                    .any(|a| a.kind == request.kind && a.home == request.home)
            };
            let single_taken = !request.kind.supports_multiple_accounts()
                && state.config.accounts.iter().any(|a| a.kind == request.kind);
            if exists(&state) || single_taken {
                continue;
            }
            // A folder named like an id ("codex-mwoss9s0" from Herdr) keeps that id.
            let base = request
                .home
                .as_ref()
                .and_then(|home| home.file_name()?.to_str().map(str::to_owned))
                .filter(|name| AccountId::new(name.clone()).is_ok())
                .unwrap_or_else(|| request.kind.slug().to_owned());
            let id = state.unused_id(&base);
            let mut account = Account::new(id.clone(), request.kind, request.home);
            account.label = request.label.as_deref().and_then(normalize_label);
            state.config.accounts.push(account);
            added.push(id);
        }
        if !added.is_empty() {
            self.save_config(&state)?;
            drop(state);
            self.changed();
        }
        Ok(added)
    }

    /// A new sign-in with its own config folder (Codex, Claude), or the single Antigravity
    /// one. The caller then runs [`Self::sign_in`].
    pub fn create_account(
        &self,
        kind: ProviderKind,
        label: Option<&str>,
    ) -> Result<AccountId, ServiceError> {
        self.writable()?;
        let mut state = self.lock();
        if !kind.supports_multiple_accounts()
            && state.config.accounts.iter().any(|a| a.kind == kind)
        {
            return Err(ServiceError::SingleAccountOnly(kind));
        }
        let now = self.deps.clock.now().as_millis().max(0) as u64;
        let base = if kind.supports_multiple_accounts() {
            format!("{}-{}", kind.slug(), base36(now))
        } else {
            kind.slug().to_owned()
        };
        let id = state.unused_id(&base);
        let home = if kind.supports_multiple_accounts() {
            Some(
                self.deps
                    .provisioner
                    .provision(kind, &id)
                    .map_err(|e| ServiceError::Store(e.0))?,
            )
        } else {
            None
        };
        let mut account = Account::new(id.clone(), kind, home);
        account.label = label.and_then(normalize_label);
        state.config.accounts.push(account);
        self.save_config(&state)?;
        drop(state);
        self.changed();
        Ok(id)
    }

    /// Runs the CLI's browser sign-in for the account, then reads its limits. A second call
    /// for the same account replaces the first.
    pub async fn sign_in(
        &self,
        id: &AccountId,
        progress: &(dyn Fn(SignInProgress) + Send + Sync),
    ) -> Result<(), SignInError> {
        let (account, registration, generation) = {
            let mut state = self.lock();
            let account = state
                .account(id)
                .cloned()
                .ok_or_else(|| SignInError::Failed(format!("unknown account {id}")))?;
            let (handle, registration) = AbortHandle::new_pair();
            state.next_sign_in += 1;
            let generation = state.next_sign_in;
            if let Some((_, previous)) = state.sign_ins.insert(id.clone(), (generation, handle)) {
                previous.abort();
            }
            (account, registration, generation)
        };
        self.changed();
        let outcome =
            Abortable::new(self.deps.sign_in.sign_in(&account, progress), registration).await;
        {
            let mut state = self.lock();
            // Clear only our own registration, never a newer sign-in's.
            if state
                .sign_ins
                .get(id)
                .is_some_and(|(g, _)| *g == generation)
            {
                state.sign_ins.remove(id);
            }
            state.identity_checked.remove(id);
        }
        self.changed();
        let result = outcome.unwrap_or(Err(SignInError::Cancelled));
        if result.is_ok() {
            {
                // A read that started before the sign-in finished would report the old
                // state; it reads again when it ends. The refresh below then returns at once,
                // so the new numbers arrive after this call returns.
                let mut state = self.lock();
                if state.refreshing.contains(id) {
                    state.outdated.insert(id.clone());
                }
            }
            self.refresh(id, RefreshMode::Force).await;
        }
        result
    }

    pub fn cancel_sign_in(&self, id: &AccountId) {
        let running = self.lock().sign_ins.remove(id);
        if let Some((_, handle)) = running {
            handle.abort();
            self.changed();
        }
    }

    pub fn rename(&self, id: &AccountId, label: Option<&str>) -> Result<(), ServiceError> {
        self.writable()?;
        let mut state = self.lock();
        state.account_mut(id)?.label = label.and_then(normalize_label);
        self.save_config(&state)?;
        drop(state);
        self.changed();
        Ok(())
    }

    /// Stops watching; the CLI's folder and its sign-in are left alone.
    pub fn remove(&self, id: &AccountId) -> Result<(), ServiceError> {
        self.writable()?;
        let mut state = self.lock();
        let before = state.config.accounts.len();
        state.config.accounts.retain(|a| &a.id != id);
        if state.config.accounts.len() == before {
            return Err(ServiceError::UnknownAccount(id.clone()));
        }
        state.usage.remove(id);
        state.identity_checked.remove(id);
        state.alerts.forget_account(id);
        // A read still running belongs to the removed account, even if one with the same
        // id is added before it ends.
        if state.refreshing.contains(id) {
            state.outdated.insert(id.clone());
        }
        if let Some((_, handle)) = state.sign_ins.remove(id) {
            handle.abort();
        }
        self.save_config(&state)?;
        let cache = state.cache();
        drop(state);
        self.save_cache(&cache);
        self.changed();
        Ok(())
    }

    pub fn update_account(&self, id: &AccountId, patch: AccountPatch) -> Result<(), ServiceError> {
        self.writable()?;
        let mut state = self.lock();
        let account = state.account_mut(id)?;
        if let Some(enabled) = patch.enabled {
            account.enabled = enabled;
        }
        if let Some(in_tray) = patch.in_tray {
            account.in_tray = in_tray;
        }
        self.save_config(&state)?;
        drop(state);
        self.changed();
        Ok(())
    }

    /// `ids` must list every account exactly once.
    pub fn reorder(&self, ids: &[AccountId]) -> Result<(), ServiceError> {
        self.writable()?;
        let mut state = self.lock();
        let accounts = &state.config.accounts;
        let unique: HashSet<&AccountId> = ids.iter().collect();
        let complete = ids.len() == accounts.len()
            && unique.len() == ids.len()
            && accounts.iter().all(|a| unique.contains(&a.id));
        if !complete {
            return Err(ServiceError::InvalidOrder);
        }
        let position: HashMap<&AccountId, usize> =
            ids.iter().enumerate().map(|(i, id)| (id, i)).collect();
        let mut accounts = state.config.accounts.clone();
        accounts.sort_by_key(|a| position[&a.id]);
        state.config.accounts = accounts;
        self.save_config(&state)?;
        drop(state);
        self.changed();
        Ok(())
    }

    // ---- Settings ----

    pub fn update_settings(&self, settings: Settings) -> Result<(), ServiceError> {
        self.writable()?;
        let mut state = self.lock();
        // Onboarding completion is its own use case; a settings form cannot undo it.
        let completed = state.config.settings.onboarding_completed;
        state.config.settings = Settings {
            onboarding_completed: completed || settings.onboarding_completed,
            ..settings
        };
        self.save_config(&state)?;
        drop(state);
        self.changed();
        Ok(())
    }

    pub fn complete_onboarding(&self) -> Result<(), ServiceError> {
        self.writable()?;
        let mut state = self.lock();
        state.config.settings.onboarding_completed = true;
        self.save_config(&state)?;
        drop(state);
        self.changed();
        Ok(())
    }
}

#[cfg(test)]
#[path = "service_tests.rs"]
mod tests;
