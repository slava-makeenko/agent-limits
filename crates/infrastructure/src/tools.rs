//! Finding the providers' CLIs.
//!
//! An app started from Finder / the Dock on macOS gets a bare PATH
//! (`/usr/bin:/bin:/usr/sbin:/sbin`), so `codex`, `claude` and `agy` would not be found,
//! and a CLI installed through npm would not find `node`. The search path is therefore
//! built once at startup from the login shell's PATH, this process's PATH and the usual
//! install folders.

use std::collections::HashSet;
use std::ffi::{OsStr, OsString};
use std::path::{Path, PathBuf};

/// The search path for CLIs, also passed to every child as its PATH.
#[derive(Debug, Clone)]
pub struct Toolbox {
    path_env: OsString,
}

impl Toolbox {
    /// Builds the search path. Asks the login shell on Unix (at most ~3 s), so call it
    /// once, off the UI thread.
    pub fn detect() -> Self {
        let mut dirs: Vec<PathBuf> = Vec::new();
        #[cfg(unix)]
        if let Some(shell_path) = login_shell_path() {
            dirs.extend(std::env::split_paths(&shell_path));
        }
        if let Some(own) = std::env::var_os("PATH") {
            dirs.extend(std::env::split_paths(&own));
        }
        dirs.extend(install_dirs());
        Self::from_dirs(dirs)
    }

    pub fn from_dirs(dirs: impl IntoIterator<Item = PathBuf>) -> Self {
        let mut seen = HashSet::new();
        let unique: Vec<PathBuf> = dirs
            .into_iter()
            .filter(|dir| !dir.as_os_str().is_empty() && seen.insert(dir.clone()))
            .collect();
        let path_env = std::env::join_paths(unique).unwrap_or_default();
        Self { path_env }
    }

    pub fn path_env(&self) -> &OsStr {
        &self.path_env
    }

    /// Full path of a CLI (`codex`, `claude`, `agy`; `.exe` / `.cmd` on Windows).
    pub fn find(&self, name: &str) -> Option<PathBuf> {
        which::which_in(name, Some(&self.path_env), std::env::temp_dir()).ok()
    }
}

/// Where the three CLIs install themselves besides the shell's PATH.
fn install_dirs() -> Vec<PathBuf> {
    let Some(home) = dirs::home_dir() else {
        return Vec::new();
    };
    let mut dirs = vec![
        home.join(".local/bin"),
        home.join(".claude/local"),
        home.join(".npm-global/bin"),
        home.join(".bun/bin"),
        home.join(".volta/bin"),
        home.join(".cargo/bin"),
    ];
    if cfg!(target_os = "macos") {
        dirs.extend(["/opt/homebrew/bin", "/usr/local/bin"].map(PathBuf::from));
    } else if cfg!(target_os = "linux") {
        dirs.extend(["/usr/local/bin", "/home/linuxbrew/.linuxbrew/bin"].map(PathBuf::from));
        dirs.push(home.join(".linuxbrew/bin"));
    } else if cfg!(windows) {
        if let Some(app_data) = std::env::var_os("APPDATA") {
            dirs.push(Path::new(&app_data).join("npm"));
        }
        if let Some(local) = std::env::var_os("LOCALAPPDATA") {
            dirs.push(Path::new(&local).join("Programs").join("claude"));
            dirs.push(
                Path::new(&local)
                    .join("Microsoft")
                    .join("WinGet")
                    .join("Links"),
            );
        }
    }
    dirs
}

/// PATH as an interactive login shell sets it (where Homebrew, nvm and friends add
/// themselves). `None` if the shell does not answer within 3 s.
#[cfg(unix)]
fn login_shell_path() -> Option<OsString> {
    use std::process::{Command, Stdio};
    use std::time::{Duration, Instant};

    const MARK: &str = "__AGENT_LIMITS_PATH__";
    let shell = std::env::var_os("SHELL").unwrap_or_else(|| "/bin/zsh".into());
    let mut child = Command::new(shell)
        .args(["-ilc", &format!("printf '{MARK}%s{MARK}' \"$PATH\"")])
        .stdin(Stdio::null())
        .stdout(Stdio::piped())
        .stderr(Stdio::null())
        .spawn()
        .ok()?;
    let deadline = Instant::now() + Duration::from_secs(3);
    loop {
        match child.try_wait() {
            Ok(Some(_)) => break,
            Ok(None) if Instant::now() < deadline => std::thread::sleep(Duration::from_millis(20)),
            _ => {
                let _ = child.kill();
                let _ = child.wait();
                return None;
            }
        }
    }
    let mut output = String::new();
    std::io::Read::read_to_string(&mut child.stdout.take()?, &mut output).ok()?;
    let start = output.find(MARK)? + MARK.len();
    let end = start + output[start..].find(MARK)?;
    Some(OsString::from(&output[start..end]))
}

#[cfg(all(test, unix))]
mod tests {
    use super::*;

    #[test]
    fn finds_programs_on_its_own_path_only() {
        let tools = Toolbox::from_dirs([PathBuf::from("/bin"), PathBuf::from("/bin")]);
        assert_eq!(tools.path_env(), OsStr::new("/bin"));
        assert_eq!(tools.find("sh"), Some(PathBuf::from("/bin/sh")));
        assert_eq!(tools.find("agent-limits-no-such-tool"), None);
    }
}
