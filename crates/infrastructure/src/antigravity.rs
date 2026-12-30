//! Antigravity CLI: `agy usage --json` lists quota groups, each with a 5-hour and a weekly
//! bucket. It reports the remaining fraction and costs no tokens.

use std::sync::Arc;
use std::time::{Duration, SystemTime};

use async_trait::async_trait;
use limits_application::ports::UsageReader;
use limits_domain::{
    Account, FIVE_HOURS, SnapshotSource, Timestamp, UsageError, UsageSnapshot, UsageWindow, WEEK,
};
use serde_json::Value;

use crate::codex::map_process_error;
use crate::json::{number, text, timestamp};
use crate::process::{Spec, run};
use crate::tools::Toolbox;

/// `agy usage` asks the service and can be slow.
const LIMIT: Duration = Duration::from_secs(45);
const STATUS_LIMIT: Duration = Duration::from_secs(10);

pub struct AntigravityReader {
    tools: Arc<Toolbox>,
}

impl AntigravityReader {
    pub fn new(tools: Arc<Toolbox>) -> Self {
        Self { tools }
    }

    /// `agy login --status`: exit 0 when signed in.
    pub async fn signed_in(&self) -> Result<bool, UsageError> {
        let executable = self.tools.find("agy").ok_or(UsageError::NotInstalled)?;
        let spec = Spec::new(executable).args(["login", "--status"]);
        let output = run(&spec, self.tools.path_env(), STATUS_LIMIT)
            .await
            .map_err(map_process_error)?;
        Ok(output.success())
    }
}

#[async_trait]
impl UsageReader for AntigravityReader {
    async fn read(
        &self,
        _account: &Account,
        _with_identity: bool,
    ) -> Result<UsageSnapshot, UsageError> {
        let executable = self.tools.find("agy").ok_or(UsageError::NotInstalled)?;
        let spec = Spec::new(executable).args(["usage", "--json"]);
        let output = run(&spec, self.tools.path_env(), LIMIT)
            .await
            .map_err(map_process_error)?;
        let value: Value = serde_json::from_slice(&output.stdout).unwrap_or(Value::Null);
        if let Some(snapshot) = parse_usage(&value, now()) {
            return Ok(snapshot);
        }
        match self.signed_in().await {
            Ok(false) => Err(UsageError::SignedOut),
            _ if value["status"] == "SUCCESS" => Err(UsageError::NoData),
            _ => Err(UsageError::Failed(
                text(&value["response"])
                    .unwrap_or_else(|| "agy usage failed".into())
                    .chars()
                    .take(200)
                    .collect(),
            )),
        }
    }
}

fn now() -> Timestamp {
    let millis = SystemTime::now()
        .duration_since(SystemTime::UNIX_EPOCH)
        .map_or(0, |d| i64::try_from(d.as_millis()).unwrap_or(i64::MAX));
    Timestamp::from_millis(millis)
}

pub(crate) fn parse_usage(value: &Value, measured_at: Timestamp) -> Option<UsageSnapshot> {
    if value["status"] != "SUCCESS" {
        return None;
    }
    let mut windows = Vec::new();
    for group in value["command"]["data"]["groups"]
        .as_array()
        .into_iter()
        .flatten()
    {
        let Some(name) = text(&group["name"]) else {
            continue;
        };
        let mut buckets: Vec<UsageWindow> = group["buckets"]
            .as_array()
            .into_iter()
            .flatten()
            .filter_map(|bucket| {
                let minutes = match bucket["window"].as_str()? {
                    "5h" => FIVE_HOURS,
                    "weekly" => WEEK,
                    _ => return None,
                };
                let fraction =
                    number(&bucket["remaining_fraction"]).filter(|f| (0.0..=1.0).contains(f))?;
                UsageWindow::new(
                    Some(name.clone()),
                    minutes,
                    (1.0 - fraction) * 100.0,
                    timestamp(&bucket["reset_time"]),
                )
            })
            .collect();
        // 5 h before weekly inside each group, as everywhere else.
        buckets.sort_by_key(|w| w.minutes);
        windows.extend(buckets);
    }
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
    use serde_json::json;

    #[test]
    fn parses_groups_and_buckets() {
        let value = json!({
            "status": "SUCCESS",
            "usage": { "total_tokens": 0 },
            "command": { "name": "usage", "data": { "groups": [
                { "name": "Gemini Models", "buckets": [
                    { "window": "weekly", "remaining_fraction": 0.99, "reset_time": "2027-01-04T00:00:00Z" },
                    { "window": "5h", "remaining_fraction": 1, "reset_time": "2026-12-30T15:00:00Z" }
                ]},
                { "name": "Claude and GPT models", "buckets": [
                    { "window": "5h", "remaining_fraction": 1.5 },
                    { "window": "daily", "remaining_fraction": 0.5 },
                    { "window": "weekly", "remaining_fraction": 0.25 }
                ]}
            ]}}
        });
        let snapshot = parse_usage(&value, Timestamp::from_millis(0)).unwrap();
        let summary: Vec<(&str, u32, i64)> = snapshot
            .windows
            .iter()
            .map(|w| {
                (
                    w.group.as_deref().unwrap(),
                    w.minutes,
                    w.used_percent.round() as i64,
                )
            })
            .collect();
        assert_eq!(
            summary,
            vec![
                ("Gemini Models", 300, 0),
                ("Gemini Models", 10080, 1),
                ("Claude and GPT models", 10080, 75)
            ]
        );
        assert_eq!(snapshot.windows[2].resets_at, None);
    }

    #[test]
    fn failure_has_no_snapshot() {
        assert!(parse_usage(&json!({ "status": "ERROR" }), Timestamp::from_millis(0)).is_none());
        assert!(
            parse_usage(
                &json!({ "status": "SUCCESS", "command": {} }),
                Timestamp::from_millis(0)
            )
            .is_none()
        );
    }
}
