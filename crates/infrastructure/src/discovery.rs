//! Onboarding: which CLIs are installed and which sign-ins they already have.
//!
//! Looks at the CLIs' default folders, at `~/.codex-accounts/*` and `~/.claude-accounts/*`
//! (extra sign-ins, as created by this app or by the Herdr panel), and takes the names the
//! Herdr panel gave them. Each candidate is asked who is signed in, all at once.

use std::collections::HashMap;
use std::path::{Path, PathBuf};
use std::sync::Arc;

use async_trait::async_trait;
use futures::future::join_all;
use limits_application::ports::{
    AccountDiscovery, DiscoveredAccount, Discovery, ProviderAvailability,
};
use limits_domain::ProviderKind;
use serde_json::Value;

use crate::antigravity::AntigravityReader;
use crate::claude::{ClaudeReader, claude_home};
use crate::codex::{CodexReader, codex_home};
use crate::provision::HomeProvisioner;
use crate::tools::Toolbox;

pub fn cli_name(kind: ProviderKind) -> &'static str {
    match kind {
        ProviderKind::Codex => "codex",
        ProviderKind::Claude => "claude",
        ProviderKind::Antigravity => "agy",
    }
}

pub struct CliDiscovery {
    tools: Arc<Toolbox>,
    codex: Arc<CodexReader>,
    claude: Arc<ClaudeReader>,
    antigravity: Arc<AntigravityReader>,
    home: Option<PathBuf>,
}

struct Candidate {
    kind: ProviderKind,
    /// `None` = default folder.
    home: Option<PathBuf>,
    /// The key the Herdr panel names it by: "codex", "claude", or the folder name.
    herdr_key: String,
}

impl CliDiscovery {
    pub fn new(
        tools: Arc<Toolbox>,
        codex: Arc<CodexReader>,
        claude: Arc<ClaudeReader>,
        antigravity: Arc<AntigravityReader>,
    ) -> Self {
        Self {
            tools,
            codex,
            claude,
            antigravity,
            home: dirs::home_dir(),
        }
    }

    fn candidates(&self, installed: &HashMap<ProviderKind, bool>) -> Vec<Candidate> {
        let mut found = Vec::new();
        let provisioner = self.home.clone().map(HomeProvisioner::with_root);
        for kind in [ProviderKind::Codex, ProviderKind::Claude] {
            let default = match kind {
                ProviderKind::Codex => codex_home(None),
                _ => claude_home(None),
            };
            // The default folder counts when it exists or the CLI could sign in to it.
            if installed[&kind] || default.as_ref().is_some_and(|d| d.is_dir()) {
                found.push(Candidate {
                    kind,
                    home: None,
                    herdr_key: kind.slug().into(),
                });
            }
            let extra = provisioner.as_ref().and_then(|p| p.accounts_dir(kind));
            for dir in extra.map(|d| sorted_subdirs(&d)).unwrap_or_default() {
                let key = dir
                    .file_name()
                    .map(|n| n.to_string_lossy().into_owned())
                    .unwrap_or_default();
                found.push(Candidate {
                    kind,
                    home: Some(dir),
                    herdr_key: key,
                });
            }
        }
        if installed[&ProviderKind::Antigravity] {
            found.push(Candidate {
                kind: ProviderKind::Antigravity,
                home: None,
                herdr_key: ProviderKind::Antigravity.slug().into(),
            });
        }
        found
    }

    /// Signed in, and the email when the CLI tells it.
    async fn probe(&self, candidate: &Candidate, installed: bool) -> (bool, Option<String>) {
        if !installed {
            return (false, None);
        }
        let home = candidate.home.as_deref();
        match candidate.kind {
            ProviderKind::Codex => {
                // Asking a folder that does not exist yet would create it.
                if codex_home(home).is_none_or(|h| !h.is_dir()) {
                    return (false, None);
                }
                match self.codex.identity(home).await {
                    Ok(Some(identity)) => (true, identity.email),
                    _ => (false, None),
                }
            }
            ProviderKind::Claude => match self.claude.status(home).await {
                Ok(status) => (status.signed_in, status.identity.email),
                Err(_) => (false, None),
            },
            ProviderKind::Antigravity => {
                (self.antigravity.signed_in().await.unwrap_or(false), None)
            }
        }
    }
}

#[async_trait]
impl AccountDiscovery for CliDiscovery {
    async fn discover(&self) -> Discovery {
        let providers: Vec<ProviderAvailability> = ProviderKind::ALL
            .iter()
            .map(|kind| {
                let path = self.tools.find(cli_name(*kind));
                ProviderAvailability {
                    kind: *kind,
                    installed: path.is_some(),
                    path,
                }
            })
            .collect();
        let installed: HashMap<ProviderKind, bool> =
            providers.iter().map(|p| (p.kind, p.installed)).collect();
        let labels = self.home.as_deref().map(herdr_labels).unwrap_or_default();
        let candidates = self.candidates(&installed);
        let probes = join_all(candidates.iter().map(|c| self.probe(c, installed[&c.kind]))).await;
        let accounts = candidates
            .into_iter()
            .zip(probes)
            .map(|(candidate, (signed_in, email))| DiscoveredAccount {
                kind: candidate.kind,
                suggested_label: labels.get(&candidate.herdr_key).cloned(),
                home: candidate.home,
                signed_in,
                email,
                already_added: false,
            })
            .collect();
        Discovery {
            providers,
            accounts,
        }
    }
}

fn sorted_subdirs(dir: &Path) -> Vec<PathBuf> {
    let mut dirs: Vec<PathBuf> = std::fs::read_dir(dir)
        .into_iter()
        .flatten()
        .flatten()
        .map(|e| e.path())
        .filter(|p| {
            p.is_dir()
                && !p
                    .file_name()
                    .is_some_and(|n| n.to_string_lossy().starts_with('.'))
        })
        .collect();
    dirs.sort();
    dirs
}

/// Names given in the Herdr panel: `~/.config/herdr-app/shared.json` → "agent-limits.labels".
fn herdr_labels(home: &Path) -> HashMap<String, String> {
    let path = home.join(".config/herdr-app/shared.json");
    let Ok(bytes) = std::fs::read(path) else {
        return HashMap::new();
    };
    parse_herdr_labels(&serde_json::from_slice(&bytes).unwrap_or(Value::Null))
}

fn parse_herdr_labels(shared: &Value) -> HashMap<String, String> {
    shared["agent-limits.labels"]
        .as_object()
        .map(|labels| {
            labels
                .iter()
                .filter_map(|(key, value)| {
                    let name = value.as_str()?.trim();
                    (!name.is_empty()).then(|| (key.clone(), name.to_owned()))
                })
                .collect()
        })
        .unwrap_or_default()
}

#[cfg(test)]
mod tests {
    use super::*;
    use serde_json::json;

    #[test]
    fn reads_herdr_labels() {
        let shared = json!({ "agent-limits.labels": { "codex": "Work", "codex-abc": " Personal ", "x": "", "y": 3 } });
        let labels = parse_herdr_labels(&shared);
        assert_eq!(labels.len(), 2);
        assert_eq!(labels["codex-abc"], "Personal");
        assert!(parse_herdr_labels(&json!(null)).is_empty());
    }
}
