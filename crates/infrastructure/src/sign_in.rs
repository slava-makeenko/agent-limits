//! Signing an account in with the CLI's own browser flow (`codex login`,
//! `claude auth login`, `agy login`). The app never sees the credentials: it only starts
//! the CLI in the account's folder, shows the sign-in link the CLI prints, and waits.

use std::process::Stdio;
use std::sync::Arc;
use std::time::Duration;

use async_trait::async_trait;
use limits_application::ports::{SignInError, SignInGateway, SignInProgress};
use limits_domain::{Account, ProviderKind};
use tokio::io::{AsyncBufReadExt, BufReader};
use tokio::process::Child;
use tokio::sync::Mutex;

use crate::discovery::cli_name;
use crate::process::{Spec, terminate};
use crate::tools::Toolbox;

/// A browser sign-in that is not finished in this time is given up.
const LIMIT: Duration = Duration::from_secs(15 * 60);

pub struct CliSignIn {
    tools: Arc<Toolbox>,
    /// One sign-in per provider at a time: `codex login` listens on a fixed local port,
    /// so a second one would break the first. Indexed like [`ProviderKind::ALL`].
    turns: [Mutex<()>; ProviderKind::ALL.len()],
}

impl CliSignIn {
    pub fn new(tools: Arc<Toolbox>) -> Self {
        Self {
            tools,
            turns: std::array::from_fn(|_| Mutex::new(())),
        }
    }

    fn turn(&self, kind: ProviderKind) -> &Mutex<()> {
        let index = ProviderKind::ALL
            .iter()
            .position(|k| *k == kind)
            .unwrap_or_default();
        &self.turns[index]
    }
}

/// Stops the CLI when the sign-in is cancelled (the future dropped) or times out.
struct Running(Child);

impl Drop for Running {
    fn drop(&mut self) {
        if matches!(self.0.try_wait(), Ok(None)) {
            terminate(&mut self.0);
        }
    }
}

fn spec(kind: ProviderKind, executable: std::path::PathBuf, account: &Account) -> Spec {
    let spec = Spec::new(executable).env_remove("CLAUDECODE");
    let spec = match kind {
        ProviderKind::Codex => spec.arg("login"),
        ProviderKind::Claude => spec.args(["auth", "login", "--claudeai"]),
        ProviderKind::Antigravity => spec.arg("login"),
    };
    // The default account signs in to the default folder, as it is read from (see the
    // readers' specs).
    match (&account.home, kind) {
        (Some(home), ProviderKind::Codex) => spec.env("CODEX_HOME", home),
        (Some(home), ProviderKind::Claude) => spec.env("CLAUDE_CONFIG_DIR", home),
        (None, ProviderKind::Codex) => spec.env_remove("CODEX_HOME"),
        (None, ProviderKind::Claude) => spec.env_remove("CLAUDE_CONFIG_DIR"),
        _ => spec,
    }
}

#[async_trait]
impl SignInGateway for CliSignIn {
    async fn sign_in(
        &self,
        account: &Account,
        progress: &(dyn Fn(SignInProgress) + Send + Sync),
    ) -> Result<(), SignInError> {
        let executable = self
            .tools
            .find(cli_name(account.kind))
            .ok_or(SignInError::NotInstalled)?;
        // Waits for an earlier sign-in of this provider; cancelling drops the wait.
        let _turn = self.turn(account.kind).lock().await;
        let mut command = spec(account.kind, executable, account).command(self.tools.path_env());
        // stdin stays open and silent: some CLIs stop waiting when it closes.
        command.stdin(Stdio::piped()).stderr(Stdio::piped());
        let mut child = command
            .spawn()
            .map_err(|e| SignInError::Failed(e.to_string()))?;
        let stdout = child.stdout.take();
        let stderr = child.stderr.take();
        let mut running = Running(child);

        let work = async {
            let mut out = stdout.map(|s| BufReader::new(s).lines());
            let mut err = stderr.map(|s| BufReader::new(s).lines());
            let mut shown = Vec::new();
            let mut last_line = String::new();
            loop {
                let line = tokio::select! {
                    line = async { out.as_mut()?.next_line().await.ok().flatten() }, if out.is_some() => {
                        if line.is_none() { out = None; }
                        line
                    }
                    line = async { err.as_mut()?.next_line().await.ok().flatten() }, if err.is_some() => {
                        if line.is_none() { err = None; }
                        line
                    }
                    else => break,
                };
                let Some(line) = line else { continue };
                let clean = strip_ansi(&line);
                if let Some(url) = find_url(&clean)
                    && !shown.contains(&url)
                {
                    shown.push(url.clone());
                    progress(SignInProgress::Url(url));
                }
                if !clean.trim().is_empty() {
                    last_line = clean.trim().chars().take(200).collect();
                }
            }
            let status = running
                .0
                .wait()
                .await
                .map_err(|e| SignInError::Failed(e.to_string()))?;
            if status.success() {
                Ok(())
            } else if last_line.is_empty() {
                Err(SignInError::Failed(format!("sign-in exited with {status}")))
            } else {
                Err(SignInError::Failed(last_line))
            }
        };
        tokio::time::timeout(LIMIT, work)
            .await
            .unwrap_or_else(|_| Err(SignInError::Failed("sign-in timed out".into())))
    }
}

/// Drops terminal colour codes (`ESC [ … letter`).
fn strip_ansi(line: &str) -> String {
    let mut out = String::with_capacity(line.len());
    let mut chars = line.chars().peekable();
    while let Some(c) = chars.next() {
        if c == '\u{1b}' && chars.peek() == Some(&'[') {
            chars.next();
            for next in chars.by_ref() {
                if next.is_ascii_alphabetic() {
                    break;
                }
            }
        } else {
            out.push(c);
        }
    }
    out
}

/// The first https link in a line.
fn find_url(line: &str) -> Option<String> {
    let start = line.find("https://")?;
    let url: String = line[start..]
        .chars()
        .take_while(|c| !c.is_whitespace() && !matches!(c, '"' | '\'' | '<' | '>' | ')' | ']'))
        .collect();
    let url = url.trim_end_matches(['.', ',']);
    (url.len() > "https://".len()).then(|| url.to_owned())
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn finds_links_in_cli_output() {
        let line = "\u{1b}[1mIf your browser did not open, navigate to this URL to authenticate:\u{1b}[0m https://auth.openai.com/oauth/authorize?client_id=x&state=y.";
        let clean = strip_ansi(line);
        assert!(!clean.contains('\u{1b}'));
        assert_eq!(
            find_url(&clean).as_deref(),
            Some("https://auth.openai.com/oauth/authorize?client_id=x&state=y")
        );
        assert_eq!(
            find_url("(see https://claude.ai/oauth?code=1)").as_deref(),
            Some("https://claude.ai/oauth?code=1")
        );
        assert_eq!(
            find_url("Starting local login server on http://localhost:1455"),
            None
        );
        assert_eq!(find_url("https:// "), None);
    }

    /// Two sign-ins of one provider must not run at once (fixed local callback port).
    #[cfg(unix)]
    #[tokio::test]
    async fn sign_ins_of_one_provider_take_turns() {
        use limits_domain::AccountId;
        use std::os::unix::fs::PermissionsExt;
        use std::path::PathBuf;

        let dir = std::env::temp_dir().join(format!("agent-limits-signin-{}", std::process::id()));
        std::fs::create_dir_all(&dir).unwrap();
        let log = dir.join("log");
        let script = dir.join("codex");
        std::fs::write(
            &script,
            format!(
                "#!/bin/sh\necho start >> '{0}'\nsleep 0.3\necho end >> '{0}'\n",
                log.display()
            ),
        )
        .unwrap();
        std::fs::set_permissions(&script, std::fs::Permissions::from_mode(0o755)).unwrap();
        let gateway = CliSignIn::new(Arc::new(Toolbox::from_dirs([
            dir.clone(),
            PathBuf::from("/bin"),
            PathBuf::from("/usr/bin"),
        ])));
        let account = |id: &str| {
            Account::new(
                AccountId::new(id).unwrap(),
                ProviderKind::Codex,
                Some(dir.clone()),
            )
        };
        let (a, b) = (account("codex-a"), account("codex-b"));
        let quiet = |_: SignInProgress| {};
        let (first, second) =
            tokio::join!(gateway.sign_in(&a, &quiet), gateway.sign_in(&b, &quiet));
        assert!(first.is_ok() && second.is_ok());
        let written = std::fs::read_to_string(&log).unwrap();
        std::fs::remove_dir_all(&dir).ok();
        assert_eq!(
            written.lines().collect::<Vec<_>>(),
            ["start", "end", "start", "end"]
        );
    }
}
