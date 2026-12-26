//! The time as the run's records write it.

use std::time::{SystemTime, UNIX_EPOCH};

/// Epoch milliseconds with their fraction, as JS's `Date.now()` and `performance` give them.
pub fn now_ms() -> f64 {
    SystemTime::now()
        .duration_since(UNIX_EPOCH)
        .map_or(0.0, |d| d.as_secs_f64() * 1000.0)
}

/// The time now as JavaScript's `toISOString` writes it: milliseconds, UTC, `Z`.
pub fn now_iso() -> String {
    format!("{:.3}", jiff::Timestamp::now())
}

/// `JSON.stringify(new Date(ms))`: ISO 8601 in UTC with milliseconds, quoted; `null` outside the
/// years -9999 to 9999 that `jiff` holds.
pub fn iso(ms: i64) -> String {
    jiff::Timestamp::from_millisecond(ms).map_or_else(|_| "null".into(), |t| format!("\"{t:.3}\""))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_date_is_written_as_javascript_writes_it() {
        assert_eq!(iso(0), "\"1970-01-01T00:00:00.000Z\"");
        assert_eq!(iso(1_794_513_600_120), "\"2026-11-12T20:00:00.120Z\"");
        assert_eq!(iso(951_782_400_000), "\"2000-02-29T00:00:00.000Z\"");
        assert_eq!(iso(-1), "\"1969-12-31T23:59:59.999Z\"");
        assert!(now_iso().ends_with('Z') && now_iso().len() == 24);
    }
}
