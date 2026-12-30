use std::fmt;

/// How worrying the remaining share of a window is.
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub enum Level {
    Normal,
    Warning,
    Critical,
}

/// Remaining-percent thresholds: at or below `warning` a window turns yellow, at or below
/// `critical` red. Defaults match the Herdr panel: 30 % and 10 %.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Thresholds {
    warning: u8,
    critical: u8,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct InvalidThresholds {
    pub warning: u8,
    pub critical: u8,
}

impl fmt::Display for InvalidThresholds {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(
            f,
            "thresholds need critical < warning <= 100, got warning {} and critical {}",
            self.warning, self.critical
        )
    }
}

impl std::error::Error for InvalidThresholds {}

impl Default for Thresholds {
    fn default() -> Self {
        Self::DEFAULT
    }
}

impl Thresholds {
    pub const DEFAULT: Self = Self {
        warning: 30,
        critical: 10,
    };

    pub fn new(warning: u8, critical: u8) -> Result<Self, InvalidThresholds> {
        if critical < warning && warning <= 100 {
            Ok(Self { warning, critical })
        } else {
            Err(InvalidThresholds { warning, critical })
        }
    }

    pub const fn warning(self) -> u8 {
        self.warning
    }

    pub const fn critical(self) -> u8 {
        self.critical
    }

    pub fn level_of(self, remaining_percent: f64) -> Level {
        if remaining_percent <= f64::from(self.critical) {
            Level::Critical
        } else if remaining_percent <= f64::from(self.warning) {
            Level::Warning
        } else {
            Level::Normal
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn classifies_remaining_share() {
        let thresholds = Thresholds::DEFAULT;
        assert_eq!(thresholds.level_of(100.0), Level::Normal);
        assert_eq!(thresholds.level_of(30.5), Level::Normal);
        assert_eq!(thresholds.level_of(30.0), Level::Warning);
        assert_eq!(thresholds.level_of(10.0), Level::Critical);
        assert_eq!(thresholds.level_of(0.0), Level::Critical);
    }

    #[test]
    fn rejects_inverted_thresholds() {
        assert!(Thresholds::new(20, 20).is_err());
        assert!(Thresholds::new(10, 30).is_err());
        assert!(Thresholds::new(101, 10).is_err());
        assert!(Thresholds::new(50, 0).is_ok());
    }
}
