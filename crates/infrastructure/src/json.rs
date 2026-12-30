//! Small helpers for reading the CLIs' loosely typed JSON.

use limits_domain::Timestamp;
use serde_json::Value;
use time::OffsetDateTime;
use time::format_description::well_known::Rfc3339;

/// A finite number (not a bool).
pub(crate) fn number(value: &Value) -> Option<f64> {
    value.as_f64().filter(|n| n.is_finite())
}

pub(crate) fn text(value: &Value) -> Option<String> {
    value
        .as_str()
        .map(str::trim)
        .filter(|s| !s.is_empty())
        .map(str::to_owned)
}

/// Unix seconds (number) or an RFC 3339 string.
pub(crate) fn timestamp(value: &Value) -> Option<Timestamp> {
    if let Some(seconds) = number(value) {
        return Timestamp::from_secs_f64(seconds);
    }
    let parsed = OffsetDateTime::parse(value.as_str()?, &Rfc3339).ok()?;
    let millis = parsed.unix_timestamp_nanos() / 1_000_000;
    i64::try_from(millis).ok().map(Timestamp::from_millis)
}

#[cfg(test)]
mod tests {
    use super::*;
    use serde_json::json;

    #[test]
    fn parses_both_time_forms() {
        assert_eq!(
            timestamp(&json!(1_798_665_995)),
            Some(Timestamp::from_millis(1_798_665_995_000))
        );
        assert_eq!(
            timestamp(&json!("2026-12-30T10:00:00.500Z")),
            Some(Timestamp::from_millis(1_798_624_800_500))
        );
        assert_eq!(timestamp(&json!("soon")), None);
        assert_eq!(timestamp(&json!(null)), None);
        assert_eq!(timestamp(&json!(true)), None);
    }
}
