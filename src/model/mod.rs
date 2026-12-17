use std::time::Duration;

use crate::sampler::Sample;
use crate::source::cpu::CpuCounters;
use crate::source::disk::DiskRaw;
use crate::source::proc::ProcRaw;
use crate::source::system::{self, SystemInfo};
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

/// One process as the table shows it. The key is the PID plus the start time: Linux reuses PIDs, so a PID alone could
/// land a selection on a different process.
#[derive(Clone, Debug, PartialEq)]
pub struct ProcView {
    pub key: (u32, u64),
    pub pid: u32,
    pub name: String,
    /// Percent of one core, so a multi-threaded process can exceed 100.
    pub cpu: f32,
    pub mem: u64,
    pub state: char,
    pub uid: u32,
    pub ppid: u32,
}

/// What the view shows: the latest values and the last 60 s of the ones that are drawn as graphs. It reads no files and
/// draws nothing; everything that needs two samples (percentages, speeds) is derived here from their timestamps.
pub struct Model {
    prev: Option<Sample>,
    /// Clock ticks per second, which process CPU times are counted in.
    clk_tck: u64,
    /// Empty unless the sampler was asked to read processes.
    pub procs: Vec<ProcView>,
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
    /// What the machine is; read once.
    pub system: SystemInfo,
}

impl Model {
    pub fn new() -> Model {
        Model {
            prev: None,
            clk_tck: rustix::param::clock_ticks_per_second().max(1),
            procs: Vec::new(),
            cpu: History::new(WINDOW, CAP),
            threads: Vec::new(),
            load: None,
            temp: None,
            mem: None,
            mem_used: History::new(WINDOW, CAP),
            disks: Vec::new(),
            net_now: None,
            net: History::new(WINDOW, CAP),
            system: system::read(),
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
        self.procs = match &s.procs {
            Some(now) => {
                let before = self.prev.as_ref().and_then(|p| p.procs.as_deref());
                self.proc_rows(now, before, elapsed)
            }
            None => Vec::new(),
        };
        self.prev = Some(s);
    }

    /// A process present in both samples with the same PID and start time gets its CPU from the ticks between them;
    /// any other has nothing to compare with and shows 0.
    fn proc_rows(&self, now: &[ProcRaw], before: Option<&[ProcRaw]>, elapsed: Option<Duration>) -> Vec<ProcView> {
        let earlier: std::collections::HashMap<(u32, u64), u64> = before
            .unwrap_or_default()
            .iter()
            .map(|p| ((p.pid, p.start_ticks), p.cpu_ticks))
            .collect();
        now.iter()
            .map(|p| {
                let key = (p.pid, p.start_ticks);
                let cpu = match (earlier.get(&key), elapsed) {
                    (Some(&prev), Some(el)) => rate::proc_cpu(prev, p.cpu_ticks, el, self.clk_tck),
                    _ => 0.0,
                };
                ProcView {
                    key,
                    pid: p.pid,
                    name: p.name.clone(),
                    cpu,
                    mem: p.rss_bytes,
                    state: p.state,
                    uid: p.uid,
                    ppid: p.ppid,
                }
            })
            .collect()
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

    use crate::source::proc::ProcRaw;

    fn proc(pid: u32, start: u64, ticks: u64) -> ProcRaw {
        ProcRaw {
            pid,
            start_ticks: start,
            ppid: 1,
            name: format!("p{pid}"),
            state: 'S',
            uid: 1000,
            cpu_ticks: ticks,
            rss_bytes: 4096,
        }
    }

    #[test]
    fn a_reused_pid_is_a_different_process() {
        let t0 = Instant::now();
        let mut m = Model::new();
        m.clk_tck = 100;
        let mut a = empty(t0);
        a.procs = Some(vec![proc(7, 10, 1000)]);
        m.apply(a);
        let mut b = empty(t0 + Duration::from_secs(1));
        b.procs = Some(vec![proc(7, 99, 5)]);
        m.apply(b);
        assert_eq!(m.procs.len(), 1);
        assert_eq!(m.procs[0].key, (7, 99));
        // the new owner of pid 7 has no earlier ticks to compare with, so no inherited cpu
        assert_eq!(m.procs[0].cpu, 0.0);
    }

    #[test]
    fn process_cpu_is_derived_from_ticks_and_elapsed_time() {
        let t0 = Instant::now();
        let mut m = Model::new();
        m.clk_tck = 100;
        let mut a = empty(t0);
        a.procs = Some(vec![proc(7, 10, 0)]);
        m.apply(a);
        let mut b = empty(t0 + Duration::from_secs(2));
        b.procs = Some(vec![proc(7, 10, 100)]);
        m.apply(b);
        assert_eq!(m.procs[0].cpu, 50.0);
        assert_eq!(
            (m.procs[0].mem, m.procs[0].pid, m.procs[0].name.as_str()),
            (4096, 7, "p7")
        );
    }

    #[test]
    fn leaving_the_processes_view_clears_the_rows() {
        let mut m = Model::new();
        let mut a = empty(Instant::now());
        a.procs = Some(vec![proc(7, 10, 0)]);
        m.apply(a);
        assert_eq!(m.procs.len(), 1);
        m.apply(empty(Instant::now()));
        assert!(m.procs.is_empty());
    }
}
