use crate::source::cpu::CpuCounters;

pub mod history;
pub mod rate;

/// Percent busy between two samples of the same CPU line; 0 if the counters went backwards.
pub fn cpu_busy(prev: &CpuCounters, cur: &CpuCounters) -> f32 {
    let total = cur.total.saturating_sub(prev.total);
    let idle = cur.idle.saturating_sub(prev.idle);
    rate::percent(total.saturating_sub(idle), total)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn cpu_busy_between_samples() {
        let prev = CpuCounters { idle: 800, total: 1000 };
        let cur = CpuCounters { idle: 850, total: 1100 };
        assert_eq!(cpu_busy(&prev, &cur), 50.0);
        assert_eq!(cpu_busy(&cur, &cur), 0.0);
        assert_eq!(cpu_busy(&cur, &prev), 0.0);
    }
}
