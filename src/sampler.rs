//! The single reader of the system: a thread that samples once per period and never overlaps itself.

use std::sync::mpsc::{Receiver, RecvTimeoutError};
use std::time::{Duration, Instant};

use crate::source::cpu::CpuRaw;
use crate::source::disk::DiskRaw;
use crate::source::mem::MemRaw;
use crate::source::net::NetRaw;
use crate::source::proc::ProcRaw;

/// What the app wants read. Walking `/proc/<pid>/` costs far more than the other sources, so processes are read only
/// while their view is open.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Scope {
    Overview,
    WithProcesses,
}

/// Everything read at one moment. A source that failed is `None` (or empty) and its card shows no value.
#[derive(Clone, Debug)]
pub struct Sample {
    pub at: Instant,
    pub cpu: Option<CpuRaw>,
    pub load: Option<[f32; 3]>,
    pub temp: Option<f32>,
    pub mem: Option<MemRaw>,
    pub disks: Vec<DiskRaw>,
    pub net: Option<NetRaw>,
    pub procs: Option<Vec<ProcRaw>>,
}

/// How long to wait before the next read so the reads start one `period` apart; none if the read took longer.
pub fn wait_after(period: Duration, took: Duration) -> Duration {
    period.saturating_sub(took)
}

/// Read, send, wait, until the scope channel is closed. This is the only place that reads, so two reads can never
/// overlap, however slow one is. A new scope is read at once instead of waiting for the next period.
pub fn run(
    scope_rx: Receiver<Scope>,
    mut out: impl FnMut(Sample),
    mut read: impl FnMut(Scope) -> Sample,
    period: Duration,
) {
    let mut scope = Scope::Overview;
    let mut wait = Duration::ZERO;
    loop {
        match scope_rx.recv_timeout(wait) {
            Ok(new) => {
                scope = new;
                while let Ok(newer) = scope_rx.try_recv() {
                    scope = newer;
                }
            }
            Err(RecvTimeoutError::Timeout) => {}
            Err(RecvTimeoutError::Disconnected) => return,
        }
        let started = Instant::now();
        out(read(scope));
        wait = wait_after(period, started.elapsed());
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::cell::RefCell;
    use std::rc::Rc;
    use std::sync::mpsc;
    use std::time::{Duration, Instant};

    fn sample() -> Sample {
        Sample {
            at: Instant::now(),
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
    fn wait_after_subtracts_the_read_time() {
        assert_eq!(
            wait_after(Duration::from_secs(1), Duration::from_millis(300)),
            Duration::from_millis(700)
        );
    }

    #[test]
    fn wait_is_zero_when_the_read_was_slower() {
        assert_eq!(
            wait_after(Duration::from_secs(1), Duration::from_secs(2)),
            Duration::ZERO
        );
    }

    #[test]
    fn run_waits_out_the_rest_of_the_period() {
        let (tx, rx) = mpsc::channel::<Scope>();
        let starts = Rc::new(RefCell::new(Vec::new()));
        let seen = starts.clone();
        let mut tx = Some(tx);
        run(
            rx,
            |_| {},
            move |_| {
                seen.borrow_mut().push(Instant::now());
                if seen.borrow().len() == 3 {
                    tx.take();
                }
                sample()
            },
            Duration::from_millis(60),
        );
        let starts = starts.borrow();
        assert_eq!(starts.len(), 3);
        for pair in starts.windows(2) {
            assert!(
                pair[1] - pair[0] >= Duration::from_millis(50),
                "reads came faster than the period"
            );
        }
    }

    #[test]
    fn run_never_overlaps_reads() {
        let (tx, rx) = mpsc::channel::<Scope>();
        let spans = Rc::new(RefCell::new(Vec::new()));
        let seen = spans.clone();
        let mut tx = Some(tx);
        run(
            rx,
            |_| {},
            move |_| {
                let start = Instant::now();
                std::thread::sleep(Duration::from_millis(40));
                seen.borrow_mut().push((start, Instant::now()));
                if seen.borrow().len() == 3 {
                    tx.take();
                }
                sample()
            },
            Duration::from_millis(10),
        );
        let spans = spans.borrow();
        for pair in spans.windows(2) {
            assert!(pair[1].0 >= pair[0].1, "a read started before the previous one ended");
        }
    }

    #[test]
    fn run_reads_processes_only_in_the_requested_scope() {
        let (tx, rx) = mpsc::channel::<Scope>();
        tx.send(Scope::WithProcesses).unwrap();
        let scopes = Rc::new(RefCell::new(Vec::new()));
        let seen = scopes.clone();
        let mut tx = Some(tx);
        run(
            rx,
            |_| {},
            move |scope| {
                seen.borrow_mut().push(scope);
                match seen.borrow().len() {
                    1 => tx.as_ref().unwrap().send(Scope::Overview).unwrap(),
                    _ => drop(tx.take()),
                }
                sample()
            },
            Duration::from_millis(10),
        );
        assert_eq!(*scopes.borrow(), vec![Scope::WithProcesses, Scope::Overview]);
    }
}
