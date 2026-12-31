//! Codex: limits from the CLI's app-server, with its session files as a fallback.
//!
//! `codex app-server` answers `account/rateLimits/read` with the same numbers the TUI's
//! `/status` shows, without a model call; `account/read` says who is signed in. The
//! sign-in itself stays inside Codex. When the app-server cannot be reached, the newest
//! `rate_limits` record Codex wrote into its session files is used instead.

use std::fs::File;
use std::io::{Read, Seek, SeekFrom};
use std::path::{Path, PathBuf};
use std::sync::Arc;
use std::time::{Duration, SystemTime};

use async_trait::async_trait;
use limits_application::ports::UsageReader;
use limits_domain::{
    Account, AccountIdentity, SnapshotSource, Timestamp, UsageError, UsageSnapshot, UsageWindow,
};
use serde_json::{Value, json};

use crate::json::{number, text, timestamp};
use crate::process::{JsonLines, ProcessError, Spec, within};
use crate::tools::Toolbox;

const LIMIT: Duration = Duration::from_secs(20);
/// How much of the end of a session file is searched for the last limits record.
const TAIL_BYTES: u64 = 512 * 1024;

/// The folder Codex keeps an account's sign-in and sessions in.
pub fn codex_home(account_home: Option<&Path>) -> Option<PathBuf> {
    account_home
        .map(Path::to_path_buf)
        .or_else(|| dirs::home_dir().map(|home| home.join(".codex")))
}

pub(crate) fn map_process_error(error: ProcessError) -> UsageError {
    match error {
        ProcessError::Spawn(e) if e.kind() == std::io::ErrorKind::NotFound => {
            UsageError::NotInstalled
        }
        ProcessError::Timeout => UsageError::Timeout,
        other => UsageError::Failed(other.to_string()),
    }
}

pub struct CodexReader {
    tools: Arc<Toolbox>,
}

impl CodexReader {
    pub fn new(tools: Arc<Toolbox>) -> Self {
        Self { tools }
    }

    fn spec(executable: &Path, account_home: Option<&Path>) -> Spec {
        let spec = Spec::new(executable).args(["--no-daemon", "app-server", "--stdio"]);
        match account_home {
            Some(home) => spec.env("CODEX_HOME", home),
            // The default account is ~/.codex (see `codex_home`), whatever folder the
            // environment the app was started from points at.
            None => spec.env_remove("CODEX_HOME"),
        }
    }

    /// Who is signed in to this Codex folder; `Ok(None)` when nobody is.
    pub async fn identity(
        &self,
        account_home: Option<&Path>,
    ) -> Result<Option<AccountIdentity>, UsageError> {
        let executable = self.tools.find("codex").ok_or(UsageError::NotInstalled)?;
        let mut session = JsonLines::spawn(
            &Self::spec(&executable, account_home),
            self.tools.path_env(),
        )
        .map_err(map_process_error)?;
        let reply = within(LIMIT, async {
            initialize(&mut session).await?;
            call(&mut session, 2, "account/read").await
        })
        .await
        .map_err(map_process_error)?;
        parse_identity(&reply)
    }

    async fn live(
        &self,
        executable: &Path,
        account: &Account,
    ) -> Result<UsageSnapshot, UsageError> {
        let spec = Self::spec(executable, account.home.as_deref());
        let mut session =
            JsonLines::spawn(&spec, self.tools.path_env()).map_err(map_process_error)?;
        let (who, limits) = within(LIMIT, async {
            initialize(&mut session).await?;
            let who = call(&mut session, 2, "account/read").await?;
            if !matches!(parse_identity(&who), Ok(Some(_))) {
                return Ok((who, None));
            }
            let limits = call(&mut session, 3, "account/rateLimits/read").await?;
            Ok((who, Some(limits)))
        })
        .await
        .map_err(map_process_error)?;
        let identity = parse_identity(&who)?.ok_or(UsageError::SignedOut)?;
        let limits = limits.ok_or(UsageError::SignedOut)?;
        if let Some(message) = limits["error"]["message"].as_str() {
            return Err(UsageError::Failed(message.chars().take(200).collect()));
        }
        let mut snapshot = parse_rate_limits(&limits["result"], now()).ok_or(UsageError::NoData)?;
        // `account/read` is asked on every read anyway: keep who it is current, so a folder
        // signed in again as someone else shows the new e-mail with the new numbers.
        snapshot.identity = Some(identity);
        Ok(snapshot)
    }
}

#[async_trait]
impl UsageReader for CodexReader {
    async fn read(
        &self,
        account: &Account,
        _with_identity: bool,
    ) -> Result<UsageSnapshot, UsageError> {
        let executable = self.tools.find("codex").ok_or(UsageError::NotInstalled)?;
        match self.live(&executable, account).await {
            Ok(snapshot) => Ok(snapshot),
            // Signed out, missing CLI: the files would only show old numbers as current.
            Err(error @ (UsageError::SignedOut | UsageError::NotInstalled)) => Err(error),
            Err(error) => {
                let Some(home) = codex_home(account.home.as_deref()) else {
                    return Err(error);
                };
                let fallback =
                    tokio::task::spawn_blocking(move || latest_from_sessions(&home)).await;
                fallback.ok().flatten().ok_or(error)
            }
        }
    }
}

fn now() -> Timestamp {
    let millis = SystemTime::now()
        .duration_since(SystemTime::UNIX_EPOCH)
        .map_or(0, |d| i64::try_from(d.as_millis()).unwrap_or(i64::MAX));
    Timestamp::from_millis(millis)
}

async fn initialize(session: &mut JsonLines) -> Result<(), ProcessError> {
    session
        .send(&json!({
            "id": 1,
            "method": "initialize",
            "params": {
                "clientInfo": { "name": "agent_limits", "version": env!("CARGO_PKG_VERSION") },
                "capabilities": { "experimentalApi": true }
            }
        }))
        .await?;
    session.until(|v| v["id"] == 1).await?;
    session.send(&json!({ "method": "initialized" })).await
}

async fn call(session: &mut JsonLines, id: u64, method: &str) -> Result<Value, ProcessError> {
    session
        .send(&json!({ "id": id, "method": method, "params": {} }))
        .await?;
    session.until(|v| v["id"] == id).await
}

/// `account/read` reply → who is signed in, `None` when nobody is (no `account` in the
/// result). An error reply or no result at all is a failure, not a sign-out: the person
/// must not be asked to sign in again because the CLI had a problem.
fn parse_identity(reply: &Value) -> Result<Option<AccountIdentity>, UsageError> {
    if let Some(message) = reply["error"]["message"].as_str() {
        return Err(UsageError::Failed(message.chars().take(200).collect()));
    }
    match &reply["result"]["account"] {
        Value::Object(account) => Ok(Some(AccountIdentity {
            email: account.get("email").and_then(text),
            plan: account.get("planType").and_then(text),
            organization: account.get("workspaceName").and_then(text),
        })),
        Value::Null if reply["result"].is_object() => Ok(None),
        _ => Err(UsageError::Failed(
            "unexpected reply to account/read".into(),
        )),
    }
}

/// `account/rateLimits/read` result → snapshot. The `codex` pool when several are listed.
pub(crate) fn parse_rate_limits(result: &Value, measured_at: Timestamp) -> Option<UsageSnapshot> {
    let pool = match &result["rateLimitsByLimitId"]["codex"] {
        Value::Object(_) => &result["rateLimitsByLimitId"]["codex"],
        _ => &result["rateLimits"],
    };
    let windows: Vec<UsageWindow> = ["primary", "secondary"]
        .iter()
        .filter_map(|key| {
            let window = &pool[*key];
            let minutes = u32::try_from(window["windowDurationMins"].as_u64()?).ok()?;
            UsageWindow::new(
                None,
                minutes,
                number(&window["usedPercent"])?,
                timestamp(&window["resetsAt"]),
            )
        })
        .collect();
    (!windows.is_empty()).then_some(UsageSnapshot {
        windows,
        measured_at,
        source: SnapshotSource::Live,
        identity: None,
    })
}

/// One session-file line → snapshot, if it is a `rate_limits` record of the codex pool.
pub(crate) fn parse_session_record(record: &Value) -> Option<UsageSnapshot> {
    if record["type"] != "event_msg" {
        return None;
    }
    let limits = &record["payload"]["rate_limits"];
    if !matches!(limits["limit_id"].as_str(), None | Some("codex")) {
        return None;
    }
    let windows: Vec<UsageWindow> = ["primary", "secondary"]
        .iter()
        .filter_map(|key| {
            let window = &limits[*key];
            let minutes = u32::try_from(window["window_minutes"].as_u64()?).ok()?;
            UsageWindow::new(
                None,
                minutes,
                number(&window["used_percent"])?,
                timestamp(&window["resets_at"]),
            )
        })
        .collect();
    let measured_at = timestamp(&record["timestamp"])?;
    (!windows.is_empty()).then_some(UsageSnapshot {
        windows,
        measured_at,
        source: SnapshotSource::History,
        identity: None,
    })
}

/// Newest limits record across the most recently written session files
/// (`<home>/sessions/YYYY/MM/DD/rollout-*.jsonl`).
pub(crate) fn latest_from_sessions(home: &Path) -> Option<UsageSnapshot> {
    newest_session_files(&home.join("sessions"), 8)
        .iter()
        .filter_map(|path| last_record(path))
        .max_by_key(|snapshot| snapshot.measured_at)
}

/// Up to `count` newest `.jsonl` files, looking only into the newest day folders.
fn newest_session_files(root: &Path, count: usize) -> Vec<PathBuf> {
    fn sorted_dirs(dir: &Path) -> Vec<PathBuf> {
        let mut dirs: Vec<PathBuf> = std::fs::read_dir(dir)
            .into_iter()
            .flatten()
            .flatten()
            .map(|entry| entry.path())
            .filter(|path| path.is_dir())
            .collect();
        dirs.sort();
        dirs.reverse();
        dirs
    }
    let mut files: Vec<(SystemTime, PathBuf)> = Vec::new();
    let mut days_seen = 0;
    'outer: for year in sorted_dirs(root) {
        for month in sorted_dirs(&year) {
            for day in sorted_dirs(&month) {
                for entry in std::fs::read_dir(&day).into_iter().flatten().flatten() {
                    let path = entry.path();
                    if path.extension().is_some_and(|e| e == "jsonl") {
                        let modified = entry
                            .metadata()
                            .and_then(|m| m.modified())
                            .unwrap_or(SystemTime::UNIX_EPOCH);
                        files.push((modified, path));
                    }
                }
                days_seen += 1;
                if days_seen >= 3 && files.len() >= count {
                    break 'outer;
                }
            }
        }
    }
    files.sort_by_key(|(modified, _)| std::cmp::Reverse(*modified));
    files
        .into_iter()
        .take(count)
        .map(|(_, path)| path)
        .collect()
}

fn last_record(path: &Path) -> Option<UsageSnapshot> {
    let mut file = File::open(path).ok()?;
    let length = file.metadata().ok()?.len();
    file.seek(SeekFrom::Start(length.saturating_sub(TAIL_BYTES)))
        .ok()?;
    let mut tail = Vec::new();
    file.take(TAIL_BYTES).read_to_end(&mut tail).ok()?;
    let tail = String::from_utf8_lossy(&tail);
    tail.lines()
        .rev()
        .filter(|line| line.contains("\"rate_limits\""))
        .find_map(|line| parse_session_record(&serde_json::from_str(line).ok()?))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn parses_app_server_limits() {
        let result = json!({
            "rateLimits": { "primary": { "usedPercent": 99, "windowDurationMins": 300, "resetsAt": 1 } },
            "rateLimitsByLimitId": { "codex": {
                "primary": { "usedPercent": 12.5, "windowDurationMins": 300, "resetsAt": 1_798_665_995 },
                "secondary": { "usedPercent": 4, "windowDurationMins": 10080, "resetsAt": 1_799_200_884 },
                "credits": { "hasCredits": false }
            }}
        });
        let snapshot = parse_rate_limits(&result, Timestamp::from_millis(5)).unwrap();
        assert_eq!(snapshot.windows.len(), 2);
        assert_eq!(snapshot.windows[0].used_percent, 12.5);
        assert_eq!(
            snapshot.windows[0].resets_at,
            Some(Timestamp::from_millis(1_798_665_995_000))
        );
        assert_eq!(snapshot.windows[1].minutes, 10080);
        assert_eq!(snapshot.source, SnapshotSource::Live);
    }

    #[test]
    fn team_account_without_primary_keeps_secondary() {
        let result = json!({ "rateLimits": {
            "primary": null,
            "secondary": { "usedPercent": 40, "windowDurationMins": 10080, "resetsAt": null }
        }});
        let snapshot = parse_rate_limits(&result, Timestamp::from_millis(0)).unwrap();
        assert_eq!(snapshot.windows.len(), 1);
        assert_eq!(snapshot.windows[0].resets_at, None);
        assert!(parse_rate_limits(&json!({}), Timestamp::from_millis(0)).is_none());
    }

    #[test]
    fn reads_identity_or_signed_out() {
        let signed_in = json!({ "result": { "account": {
            "type": "chatgpt", "email": "me@example.com", "planType": "pro", "workspaceName": "Acme"
        }}});
        let identity = parse_identity(&signed_in).unwrap().unwrap();
        assert_eq!(identity.email.as_deref(), Some("me@example.com"));
        assert_eq!(identity.organization.as_deref(), Some("Acme"));
        assert_eq!(
            parse_identity(&json!({ "result": { "account": null } })),
            Ok(None)
        );
        // A protocol error or an odd reply is a failure, never "signed out".
        let failed = json!({ "error": { "code": -32603, "message": "internal error" } });
        assert_eq!(
            parse_identity(&failed),
            Err(UsageError::Failed("internal error".into()))
        );
        assert!(matches!(
            parse_identity(&json!({ "id": 2 })),
            Err(UsageError::Failed(_))
        ));
    }

    #[test]
    fn parses_session_records() {
        let record = json!({
            "timestamp": "2026-12-30T10:00:00Z",
            "type": "event_msg",
            "payload": { "type": "token_count", "rate_limits": {
                "limit_id": "codex",
                "primary": { "used_percent": 30.0, "window_minutes": 300, "resets_at": 1_798_665_995 },
                "secondary": null
            }}
        });
        let snapshot = parse_session_record(&record).unwrap();
        assert_eq!(snapshot.source, SnapshotSource::History);
        assert_eq!(snapshot.windows.len(), 1);
        let other_pool = json!({ "type": "event_msg", "timestamp": "2026-12-30T10:00:00Z",
            "payload": { "rate_limits": { "limit_id": "codex_other",
                "primary": { "used_percent": 1, "window_minutes": 300 } } } });
        assert!(parse_session_record(&other_pool).is_none());
    }

    #[test]
    fn finds_newest_record_in_session_files() {
        let root = std::env::temp_dir().join(format!("agent-limits-codex-{}", std::process::id()));
        let day = root.join("sessions/2026/12/30");
        std::fs::create_dir_all(&day).unwrap();
        let line = |ts: &str, used: u32| {
            format!(
                "{{\"timestamp\":\"{ts}\",\"type\":\"event_msg\",\"payload\":{{\"rate_limits\":{{\"primary\":{{\"used_percent\":{used},\"window_minutes\":300,\"resets_at\":1798665995}}}}}}}}\n"
            )
        };
        std::fs::write(
            day.join("rollout-a.jsonl"),
            format!(
                "{}{}not json\n",
                line("2026-12-30T09:00:00Z", 10),
                line("2026-12-30T09:30:00Z", 20)
            ),
        )
        .unwrap();
        std::fs::write(
            day.join("rollout-b.jsonl"),
            line("2026-12-30T08:00:00Z", 90),
        )
        .unwrap();
        let snapshot = latest_from_sessions(&root).unwrap();
        assert_eq!(snapshot.windows[0].used_percent, 20.0);
        std::fs::remove_dir_all(&root).unwrap();
        assert!(latest_from_sessions(&root).is_none());
    }
}
