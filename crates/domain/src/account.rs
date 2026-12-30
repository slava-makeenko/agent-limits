use std::fmt;
use std::path::PathBuf;

use crate::ProviderKind;

/// Longest name a person can give an account.
pub const MAX_LABEL_CHARS: usize = 40;

/// Identifier of a watched account: lowercase letters, digits and dashes, 1–64 chars,
/// starting with a letter or digit ("codex", "codex-mwoss9s0", "claude-work").
#[derive(Debug, Clone, PartialEq, Eq, Hash, PartialOrd, Ord)]
pub struct AccountId(String);

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct InvalidAccountId(pub String);

impl fmt::Display for InvalidAccountId {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(f, "invalid account id: {:?}", self.0)
    }
}

impl std::error::Error for InvalidAccountId {}

impl AccountId {
    pub fn new(value: impl Into<String>) -> Result<Self, InvalidAccountId> {
        let value = value.into();
        let mut chars = value.chars();
        let valid_first = chars
            .next()
            .is_some_and(|c| c.is_ascii_lowercase() || c.is_ascii_digit());
        let valid_rest = chars.all(|c| c.is_ascii_lowercase() || c.is_ascii_digit() || c == '-');
        if valid_first && valid_rest && value.len() <= 64 {
            Ok(Self(value))
        } else {
            Err(InvalidAccountId(value))
        }
    }

    pub fn as_str(&self) -> &str {
        &self.0
    }
}

impl fmt::Display for AccountId {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str(&self.0)
    }
}

/// One sign-in whose limits are watched.
#[derive(Debug, Clone, PartialEq)]
pub struct Account {
    pub id: AccountId,
    pub kind: ProviderKind,
    /// Name the person gave it ("Personal", "Work"); `None` shows the provider name.
    pub label: Option<String>,
    /// Config folder of the CLI for this sign-in (`CODEX_HOME`, `CLAUDE_CONFIG_DIR`);
    /// `None` uses the CLI's default folder.
    pub home: Option<PathBuf>,
    /// Limits are read only for enabled accounts.
    pub enabled: bool,
    /// Shown in the menu bar / tray, not only in the panel.
    pub in_tray: bool,
}

impl Account {
    pub fn new(id: AccountId, kind: ProviderKind, home: Option<PathBuf>) -> Self {
        Self {
            id,
            kind,
            label: None,
            home,
            enabled: true,
            in_tray: true,
        }
    }

    pub fn display_label(&self) -> &str {
        self.label.as_deref().unwrap_or(self.kind.display_name())
    }

    pub fn set_label(&mut self, raw: &str) {
        self.label = normalize_label(raw);
    }
}

/// Trims a name and caps its length; an empty name means "use the default".
pub fn normalize_label(raw: &str) -> Option<String> {
    let trimmed: String = raw.trim().chars().take(MAX_LABEL_CHARS).collect();
    let trimmed = trimmed.trim_end();
    (!trimmed.is_empty()).then(|| trimmed.to_owned())
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn validates_ids() {
        assert!(AccountId::new("codex").is_ok());
        assert!(AccountId::new("codex-mwoss9s0").is_ok());
        assert!(AccountId::new("").is_err());
        assert!(AccountId::new("-codex").is_err());
        assert!(AccountId::new("Codex").is_err());
        assert!(AccountId::new("codex/../x").is_err());
        assert!(AccountId::new("a".repeat(65)).is_err());
    }

    #[test]
    fn labels_fall_back_to_provider_name() {
        let mut account = Account::new(AccountId::new("codex").unwrap(), ProviderKind::Codex, None);
        assert_eq!(account.display_label(), "Codex");
        account.set_label("  Work  ");
        assert_eq!(account.display_label(), "Work");
        account.set_label("   ");
        assert_eq!(account.label, None);
    }

    #[test]
    fn caps_label_length() {
        let long = "й".repeat(100);
        assert_eq!(
            normalize_label(&long).unwrap().chars().count(),
            MAX_LABEL_CHARS
        );
    }
}
