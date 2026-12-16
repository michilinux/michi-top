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

/// A process's CPU use as a percentage of one core, from its cumulative clock ticks: a multi-threaded process can go
/// over 100. Ticks that went backwards, no time elapsed or no tick rate all give 0.
pub fn proc_cpu(prev_ticks: u64, cur_ticks: u64, elapsed: Duration, clk_tck: u64) -> f32 {
    let seconds = clk_tck as f64 * elapsed.as_secs_f64();
    if seconds == 0.0 || cur_ticks < prev_ticks {
        return 0.0;
    }
    (100.0 * (cur_ticks - prev_ticks) as f64 / seconds) as f32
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

    #[test]
    fn proc_cpu_is_percent_of_one_core() {
        assert_eq!(proc_cpu(0, 100, Duration::from_secs(1), 100), 100.0);
        assert_eq!(proc_cpu(0, 100, Duration::from_millis(500), 100), 200.0);
    }

    #[test]
    fn proc_cpu_zero_when_ticks_go_backwards_or_time_does_not_pass() {
        assert_eq!(proc_cpu(100, 50, Duration::from_secs(1), 100), 0.0);
        assert_eq!(proc_cpu(0, 50, Duration::ZERO, 100), 0.0);
        assert_eq!(proc_cpu(0, 50, Duration::from_secs(1), 0), 0.0);
    }
}
