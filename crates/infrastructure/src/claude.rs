//! Claude Code: limits through the CLI's own `get_usage` control request.
//!
//! `claude -p --input-format stream-json` accepts control requests on stdin; `get_usage`
//! returns the same numbers as `/usage` without a model call (no prompt is ever sent).
//! The CLI keeps its sign-in to itself; `claude auth status --json` says who is signed in.

use std::path::{Path, PathBuf};
use std::sync::Arc;
use std::time::{Duration, SystemTime};

use async_trait::async_trait;
use limits_application::ports::UsageReader;
use limits_domain::{
    Account, AccountIdentity, FIVE_HOURS, SnapshotSource, Timestamp, UsageError, UsageSnapshot,
    UsageWindow, WEEK,
};
use serde_json::{Value, json};

use crate::codex::map_process_error;
use crate::json::{number, text, timestamp};
use crate::process::{JsonLines, Spec, run, within};
use crate::tools::Toolbox;

const LIMIT: Duration = Duration::from_secs(20);
const STATUS_LIMIT: Duration = Duration::from_secs(10);
const REQUEST_ID: &str = "agent-limits-usage";

/// Weekly limits scoped to a model family, shown as their own group when present.
const SCOPED_WEEKLY: [(&str, &str); 2] =
    [("seven_day_opus", "Opus"), ("seven_day_sonnet", "Sonnet")];

/// The folder Claude Code keeps an account in (`CLAUDE_CONFIG_DIR`).
pub fn claude_home(account_home: Option<&Path>) -> Option<PathBuf> {
    account_home
        .map(Path::to_path_buf)
        .or_else(|| dirs::home_dir().map(|home| home.join(".claude")))
}

/// What `claude auth status --json` says.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ClaudeStatus {
    pub signed_in: bool,
    pub identity: AccountIdentity,
}

pub struct ClaudeReader {
    tools: Arc<Toolbox>,
}

impl ClaudeReader {
    pub fn new(tools: Arc<Toolbox>) -> Self {
        Self { tools }
    }

    fn base_spec(executable: &Path, account_home: Option<&Path>) -> Spec {
        // Started from inside a Claude Code session the variable would make it a nested one.
        let spec = Spec::new(executable).env_remove("CLAUDECODE");
        match account_home {
            Some(home) => spec.env("CLAUDE_CONFIG_DIR", home),
            // The default account is ~/.claude (see `claude_home`), whatever folder the
            // environment the app was started from points at.
            None => spec.env_remove("CLAUDE_CONFIG_DIR"),
        }
    }

    pub async fn status(&self, account_home: Option<&Path>) -> Result<ClaudeStatus, UsageError> {
        let executable = self.tools.find("claude").ok_or(UsageError::NotInstalled)?;
        let spec = Self::base_spec(&executable, account_home).args(["auth", "status", "--json"]);
        let output = run(&spec, self.tools.path_env(), STATUS_LIMIT)
            .await
            .map_err(map_process_error)?;
        let value: Value = serde_json::from_slice(&output.stdout)
            .map_err(|_| UsageError::Failed("unexpected `claude auth status` output".into()))?;
        Ok(parse_status(&value))
    }

    async fn usage(&self, executable: &Path, account: &Account) -> Result<Value, UsageError> {
        let spec = Self::base_spec(executable, account.home.as_deref()).args([
            "-p",
            "--input-format",
            "stream-json",
            "--output-format",
            "stream-json",
            "--verbose",
            "--no-session-persistence",
            "--settings",
            r#"{"disableAllHooks":true}"#,
            "--strict-mcp-config",
            "--mcp-config",
            r#"{"mcpServers":{}}"#,
        ]);
        let mut session =
            JsonLines::spawn(&spec, self.tools.path_env()).map_err(map_process_error)?;
        // stdin stays open until the answer: on EOF the CLI may quit before replying.
        within(LIMIT, async {
            session
                .send(&json!({
                    "type": "control_request",
                    "request_id": REQUEST_ID,
                    "request": { "subtype": "get_usage", "skip_behaviors": true }
                }))
                .await?;
            session
                .until(|v| {
                    v["type"] == "control_response" && v["response"]["request_id"] == REQUEST_ID
                })
                .await
        })
        .await
        .map_err(map_process_error)
    }
}

#[async_trait]
impl UsageReader for ClaudeReader {
    async fn read(
        &self,
        account: &Account,
        with_identity: bool,
    ) -> Result<UsageSnapshot, UsageError> {
        let executable = self.tools.find("claude").ok_or(UsageError::NotInstalled)?;
        let reply = self.usage(&executable, account).await?;
        let response = &reply["response"];
        if response["subtype"] != "success" {
            let reason = text(&response["error"])
                .unwrap_or_else(|| "Claude Code refused the request".into());
            return Err(UsageError::Failed(reason.chars().take(200).collect()));
        }
        let body = &response["response"];
        match parse_usage(body, now()) {
            Some(mut snapshot) => {
                if with_identity && let Ok(status) = self.status(account.home.as_deref()).await {
                    let mut identity = status.identity;
                    identity.plan = identity.plan.or_else(|| text(&body["subscription_type"]));
                    snapshot.identity = Some(identity);
                }
                Ok(snapshot)
            }
            // No limits: signed out, or signed in with an API key (no subscription).
            None => match self.status(account.home.as_deref()).await {
                Ok(status) if !status.signed_in => Err(UsageError::SignedOut),
                _ => Err(UsageError::NoData),
            },
        }
    }
}

fn now() -> Timestamp {
    let millis = SystemTime::now()
        .duration_since(SystemTime::UNIX_EPOCH)
        .map_or(0, |d| i64::try_from(d.as_millis()).unwrap_or(i64::MAX));
    Timestamp::from_millis(millis)
}

pub(crate) fn parse_status(value: &Value) -> ClaudeStatus {
    ClaudeStatus {
        signed_in: value["loggedIn"].as_bool().unwrap_or(false),
        identity: AccountIdentity {
            email: text(&value["email"]),
            plan: text(&value["subscriptionType"]).or_else(|| text(&value["planTier"])),
            organization: text(&value["orgName"]),
        },
    }
}

fn window(group: Option<&str>, minutes: u32, data: &Value) -> Option<UsageWindow> {
    let used = number(&data["utilization_precise"]).or_else(|| number(&data["utilization"]))?;
    UsageWindow::new(
        group.map(str::to_owned),
        minutes,
        used,
        timestamp(&data["resets_at"]),
    )
}

/// The `get_usage` response body → snapshot; `None` without subscription limits.
pub(crate) fn parse_usage(body: &Value, measured_at: Timestamp) -> Option<UsageSnapshot> {
    let limits = &body["rate_limits"];
    if body["rate_limits_available"] == false || !limits.is_object() {
        return None;
    }
    let mut windows: Vec<UsageWindow> = [("five_hour", FIVE_HOURS), ("seven_day", WEEK)]
        .iter()
        .filter_map(|(key, minutes)| window(None, *minutes, &limits[*key]))
        .collect();
    windows.extend(
        SCOPED_WEEKLY
            .iter()
            .filter_map(|(key, group)| window(Some(group), WEEK, &limits[*key])),
    );
    (!windows.is_empty()).then_some(UsageSnapshot {
        windows,
        measured_at,
        source: SnapshotSource::Live,
        identity: None,
    })
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn parses_usage_with_precise_numbers_and_scopes() {
        let body = json!({
            "subscription_type": "max",
            "rate_limits_available": true,
            "rate_limits": {
                "five_hour": { "utilization": 7, "utilization_precise": 6.6, "resets_at": "2026-12-30T15:00:00Z" },
                "seven_day": { "utilization": 21, "resets_at": "2027-01-02T09:00:00Z" },
                "seven_day_opus": { "utilization": 40, "resets_at": null },
                "seven_day_sonnet": null,
                "extra_usage": { "is_enabled": false }
            }
        });
        let snapshot = parse_usage(&body, Timestamp::from_millis(0)).unwrap();
        let summary: Vec<(Option<&str>, u32, f64)> = snapshot
            .windows
            .iter()
            .map(|w| (w.group.as_deref(), w.minutes, w.used_percent))
            .collect();
        assert_eq!(
            summary,
            vec![
                (None, 300, 6.6),
                (None, 10080, 21.0),
                (Some("Opus"), 10080, 40.0)
            ]
        );
        assert!(snapshot.windows[0].resets_at.is_some());
    }

    #[test]
    fn no_limits_when_unavailable() {
        let signed_out = json!({ "rate_limits_available": false, "rate_limits": null });
        assert!(parse_usage(&signed_out, Timestamp::from_millis(0)).is_none());
        let empty = json!({ "rate_limits": { "five_hour": null } });
        assert!(parse_usage(&empty, Timestamp::from_millis(0)).is_none());
    }

    #[test]
    fn parses_auth_status() {
        let status = parse_status(&json!({
            "loggedIn": true, "email": "me@example.com", "subscriptionType": "max", "orgName": "Me"
        }));
        assert!(status.signed_in);
        assert_eq!(status.identity.plan.as_deref(), Some("max"));
        assert!(!parse_status(&json!({ "loggedIn": false })).signed_in);
        assert!(!parse_status(&json!("garbage")).signed_in);
    }
}
