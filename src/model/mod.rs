use std::time::Duration;

use crate::sampler::Sample;
use crate::source::cpu::CpuCounters;
use crate::source::disk::DiskRaw;
use history::History;

pub mod history;
pub mod rate;

/// How much past the graphs show, and the most points kept for it whatever the sampling rate.
pub const WINDOW: Duration = Duration::from_secs(60);
const CAP: usize = 120;

/// Memory as the card shows it, in KiB.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct MemView {
    pub used_kib: u64,
    pub total_kib: u64,
    pub cached_kib: u64,
    pub swap_used_kib: u64,
    pub swap_total_kib: u64,
}

/// Network speed in bytes per second.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct NetRate {
    pub down: f64,
    pub up: f64,
}

/// What the view shows: the latest values and the last 60 s of the ones that are drawn as graphs. It reads no files and
/// draws nothing; everything that needs two samples (percentages, speeds) is derived here from their timestamps.
pub struct Model {
    prev: Option<Sample>,
    /// Total CPU use in percent.
    pub cpu: History<f32>,
    /// The latest use of each hardware thread in percent.
    pub threads: Vec<f32>,
    pub load: Option<[f32; 3]>,
    pub temp: Option<f32>,
    pub mem: Option<MemView>,
    /// Used memory in KiB.
    pub mem_used: History<f32>,
    pub disks: Vec<DiskRaw>,
    pub net_now: Option<NetRate>,
    pub net: History<NetRate>,
}

impl Model {
    pub fn new() -> Model {
        Model {
            prev: None,
            cpu: History::new(WINDOW, CAP),
            threads: Vec::new(),
            load: None,
            temp: None,
            mem: None,
            mem_used: History::new(WINDOW, CAP),
            disks: Vec::new(),
            net_now: None,
            net: History::new(WINDOW, CAP),
        }
    }

    /// Take a new sample. The first one has nothing to compare with, so it gives no percentages or speeds; a source
    /// that failed leaves its value empty.
    pub fn apply(&mut self, s: Sample) {
        let elapsed = self.prev.as_ref().map(|p| s.at.saturating_duration_since(p.at));
        match (self.prev.as_ref().and_then(|p| p.cpu.as_ref()), s.cpu.as_ref()) {
            (Some(p), Some(c)) => {
                self.threads = p.threads.iter().zip(&c.threads).map(|(a, b)| cpu_busy(a, b)).collect();
                self.cpu.push(s.at, cpu_busy(&p.all, &c.all));
            }
            _ => self.threads.clear(),
        }
        self.load = s.load;
        self.temp = s.temp;
        self.mem = s.mem.map(|m| MemView {
            used_kib: m.used_kib(),
            total_kib: m.total_kib,
            cached_kib: m.cached_kib,
            swap_used_kib: m.swap_used_kib(),
            swap_total_kib: m.swap_total_kib,
        });
        if let Some(m) = &self.mem {
            self.mem_used.push(s.at, m.used_kib as f32);
        }
        self.disks = s.disks.clone();
        self.net_now = match (self.prev.as_ref().and_then(|p| p.net), s.net, elapsed) {
            (Some(p), Some(c), Some(el)) => Some(NetRate {
                down: rate::rate(p.rx, c.rx, el),
                up: rate::rate(p.tx, c.tx, el),
            }),
            _ => None,
        };
        if let Some(n) = self.net_now {
            self.net.push(s.at, n);
        }
        self.prev = Some(s);
    }
}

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

    use crate::sampler::Sample;
    use crate::source::cpu::CpuRaw;
    use crate::source::mem::MemRaw;
    use crate::source::net::NetRaw;
    use std::time::{Duration, Instant};

    fn counters(idle: u64, total: u64) -> CpuCounters {
        CpuCounters { idle, total }
    }

    /// A sample with one thread, at `at`, with the given cpu counters and network bytes.
    fn sample(at: Instant, cpu: (u64, u64), net: (u64, u64)) -> Sample {
        Sample {
            at,
            cpu: Some(CpuRaw {
                all: counters(cpu.0, cpu.1),
                threads: vec![counters(cpu.0, cpu.1)],
            }),
            load: Some([0.5, 0.4, 0.3]),
            temp: Some(43.0),
            mem: Some(MemRaw {
                total_kib: 1000,
                available_kib: 400,
                cached_kib: 300,
                swap_total_kib: 0,
                swap_free_kib: 0,
            }),
            disks: Vec::new(),
            net: Some(NetRaw { rx: net.0, tx: net.1 }),
            procs: None,
        }
    }

    fn empty(at: Instant) -> Sample {
        Sample {
            at,
            cpu: None,
            load: None,
            temp: None,
            mem: None,
            disks: Vec::new(),
            net: None,
            procs: None,
        }
    }

    #[test]
    fn apply_two_samples_derives_cpu_and_net_rate() {
        let t0 = Instant::now();
        let mut m = Model::new();
        m.apply(sample(t0, (800, 1000), (0, 0)));
        m.apply(sample(t0 + Duration::from_millis(2500), (850, 1100), (5000, 2500)));
        assert_eq!(m.cpu.iter().last().map(|(_, v)| *v), Some(50.0));
        assert_eq!(m.threads, vec![50.0]);
        assert_eq!(
            m.net_now,
            Some(NetRate {
                down: 2000.0,
                up: 1000.0
            })
        );
    }

    #[test]
    fn apply_first_sample_has_no_rates() {
        let mut m = Model::new();
        m.apply(sample(Instant::now(), (800, 1000), (10, 10)));
        assert_eq!(m.cpu.len(), 0);
        assert!(m.threads.is_empty() && m.net_now.is_none());
        assert_eq!(m.mem.map(|m| m.used_kib), Some(600));
        assert_eq!(m.temp, Some(43.0));
    }

    #[test]
    fn apply_without_swap_or_temperature_keeps_them_none() {
        let mut m = Model::new();
        let mut s = sample(Instant::now(), (800, 1000), (0, 0));
        s.temp = None;
        m.apply(s);
        assert_eq!(m.temp, None);
        assert_eq!(m.mem.map(|m| m.swap_total_kib), Some(0));
        m.apply(empty(Instant::now()));
        assert!(m.mem.is_none() && m.disks.is_empty() && m.load.is_none() && m.net_now.is_none());
    }

    #[test]
    fn apply_counter_reset_or_equal_timestamps_give_zero_not_garbage() {
        let t0 = Instant::now();
        let mut m = Model::new();
        m.apply(sample(t0, (800, 1000), (9000, 9000)));
        m.apply(sample(t0 + Duration::from_secs(1), (800, 1000), (10, 10)));
        assert_eq!(m.net_now, Some(NetRate { down: 0.0, up: 0.0 }));
        m.apply(sample(t0 + Duration::from_secs(1), (800, 1000), (500, 500)));
        assert_eq!(m.net_now, Some(NetRate { down: 0.0, up: 0.0 }));
        assert_eq!(m.cpu.iter().last().map(|(_, v)| *v), Some(0.0));
    }
}
