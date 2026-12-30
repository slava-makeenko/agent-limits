//! Config folders for new sign-ins: `~/.codex-accounts/<id>` and `~/.claude-accounts/<id>`.
//!
//! The Codex folder name matches the convention of the Herdr panel, so accounts added in
//! either place are found by the other.

use std::fs;
use std::path::PathBuf;

use limits_application::ports::{AccountProvisioner, StoreError};
use limits_domain::{AccountId, ProviderKind};

use crate::storage::create_private_dir;

/// Codex stores the sign-in in the folder's `auth.json` instead of the system keychain, so
/// that each account folder keeps exactly its own sign-in.
const CODEX_CONFIG: &str = "cli_auth_credentials_store = \"file\"\n";

pub struct HomeProvisioner {
    root: PathBuf,
}

impl HomeProvisioner {
    /// Folders under the person's home folder.
    pub fn new() -> Option<Self> {
        dirs::home_dir().map(Self::with_root)
    }

    pub fn with_root(root: PathBuf) -> Self {
        Self { root }
    }

    pub fn accounts_dir(&self, kind: ProviderKind) -> Option<PathBuf> {
        match kind {
            ProviderKind::Codex => Some(self.root.join(".codex-accounts")),
            ProviderKind::Claude => Some(self.root.join(".claude-accounts")),
            ProviderKind::Antigravity => None,
        }
    }
}

impl AccountProvisioner for HomeProvisioner {
    fn provision(&self, kind: ProviderKind, id: &AccountId) -> Result<PathBuf, StoreError> {
        let parent = self.accounts_dir(kind).ok_or_else(|| {
            StoreError(format!(
                "{} keeps one sign-in per computer",
                kind.display_name()
            ))
        })?;
        // `AccountId` admits only [a-z0-9-], so the folder cannot leave `parent`.
        let folder = parent.join(id.as_str());
        let error = |e: std::io::Error| StoreError(format!("{}: {e}", folder.display()));
        create_private_dir(&folder).map_err(error)?;
        if kind == ProviderKind::Codex {
            let config = folder.join("config.toml");
            if !config.exists() {
                fs::write(&config, CODEX_CONFIG).map_err(error)?;
            }
        }
        Ok(folder)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn creates_private_folders() {
        let root =
            std::env::temp_dir().join(format!("agent-limits-provision-{}", std::process::id()));
        let provisioner = HomeProvisioner::with_root(root.clone());
        let id = AccountId::new("codex-abc").unwrap();
        let folder = provisioner.provision(ProviderKind::Codex, &id).unwrap();
        assert_eq!(folder, root.join(".codex-accounts/codex-abc"));
        assert_eq!(
            fs::read_to_string(folder.join("config.toml")).unwrap(),
            CODEX_CONFIG
        );
        #[cfg(unix)]
        {
            use std::os::unix::fs::PermissionsExt;
            assert_eq!(
                fs::metadata(&folder).unwrap().permissions().mode() & 0o777,
                0o700
            );
        }
        let claude = provisioner
            .provision(ProviderKind::Claude, &AccountId::new("claude-x").unwrap())
            .unwrap();
        assert!(claude.ends_with(".claude-accounts/claude-x"));
        assert!(
            provisioner
                .provision(ProviderKind::Antigravity, &id)
                .is_err()
        );
        fs::remove_dir_all(root).unwrap();
    }
}
