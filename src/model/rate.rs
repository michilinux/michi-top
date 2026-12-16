//! Rates and percentages that never go negative, huge or NaN.

use std::time::Duration;

/// Units per second between two counter readings. A counter that went backwards (an interface that came and went) or two
/// readings with the same timestamp give 0.
pub fn rate(prev: u64, cur: u64, elapsed: Duration) -> f64 {
    if elapsed.is_zero() || cur < prev {
        return 0.0;
    }
    (cur - prev) as f64 / elapsed.as_secs_f64()
}

/// `busy` out of `total`, as a percentage; 0 when there is no total.
pub fn percent(busy: u64, total: u64) -> f32 {
    if total == 0 {
        return 0.0;
    }
    100.0 * busy as f32 / total as f32
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn rate_uses_elapsed_time() {
        assert_eq!(rate(0, 5000, Duration::from_millis(2500)), 2000.0);
    }

    #[test]
    fn rate_is_zero_when_counter_goes_backwards() {
        assert_eq!(rate(10, 5, Duration::from_secs(1)), 0.0);
    }

    #[test]
    fn rate_is_zero_for_zero_elapsed() {
        assert_eq!(rate(0, 5, Duration::ZERO), 0.0);
    }

    #[test]
    fn percent_is_zero_for_zero_total() {
        assert_eq!(percent(5, 0), 0.0);
        assert_eq!(percent(50, 100), 50.0);
    }
}
