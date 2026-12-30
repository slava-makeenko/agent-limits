/// A service whose subscription limits are shown.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, PartialOrd, Ord)]
pub enum ProviderKind {
    Codex,
    Claude,
    Antigravity,
}

impl ProviderKind {
    pub const ALL: [ProviderKind; 3] = [Self::Codex, Self::Claude, Self::Antigravity];

    /// Stable identifier used in storage and between the core and the UI.
    pub const fn slug(self) -> &'static str {
        match self {
            Self::Codex => "codex",
            Self::Claude => "claude",
            Self::Antigravity => "antigravity",
        }
    }

    pub fn from_slug(slug: &str) -> Option<Self> {
        Self::ALL.into_iter().find(|kind| kind.slug() == slug)
    }

    /// Name shown when the person did not name the account.
    pub const fn display_name(self) -> &'static str {
        match self {
            Self::Codex => "Codex",
            Self::Claude => "Claude",
            Self::Antigravity => "Antigravity",
        }
    }

    /// Whether several sign-ins can be watched side by side. Codex and Claude Code keep
    /// a sign-in per config folder; Antigravity CLI has one sign-in per user.
    pub const fn supports_multiple_accounts(self) -> bool {
        matches!(self, Self::Codex | Self::Claude)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn slugs_round_trip() {
        for kind in ProviderKind::ALL {
            assert_eq!(ProviderKind::from_slug(kind.slug()), Some(kind));
        }
        assert_eq!(ProviderKind::from_slug("cursor"), None);
    }
}
