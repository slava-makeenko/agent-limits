/// A point in time: milliseconds since the Unix epoch, UTC.
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub struct Timestamp(i64);

impl Timestamp {
    pub const fn from_millis(millis: i64) -> Self {
        Self(millis)
    }

    /// Seconds as many APIs send them (possibly fractional). `None` for NaN or infinity.
    pub fn from_secs_f64(seconds: f64) -> Option<Self> {
        if !seconds.is_finite() {
            return None;
        }
        let millis = (seconds * 1000.0).round();
        if millis.abs() > i64::MAX as f64 {
            return None;
        }
        Some(Self(millis as i64))
    }

    pub const fn as_millis(self) -> i64 {
        self.0
    }

    pub const fn plus_millis(self, millis: i64) -> Self {
        Self(self.0.saturating_add(millis))
    }

    /// Milliseconds from `self` to `later`; negative when `later` is in the past.
    pub const fn millis_until(self, later: Timestamp) -> i64 {
        later.0.saturating_sub(self.0)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn converts_fractional_seconds() {
        assert_eq!(
            Timestamp::from_secs_f64(1.5),
            Some(Timestamp::from_millis(1500))
        );
        assert_eq!(Timestamp::from_secs_f64(f64::NAN), None);
        assert_eq!(Timestamp::from_secs_f64(f64::INFINITY), None);
    }

    #[test]
    fn measures_distance() {
        let a = Timestamp::from_millis(1_000);
        assert_eq!(a.millis_until(a.plus_millis(250)), 250);
        assert_eq!(a.plus_millis(250).millis_until(a), -250);
    }
}
