//! The single reader of the system: a thread that samples once per period and never overlaps itself.

use std::sync::mpsc::{self, Receiver, RecvTimeoutError, Sender};
use std::time::{Duration, Instant};

use iced::Subscription;
use iced::futures::{SinkExt, Stream, StreamExt};

use crate::source::cpu::{self, CpuRaw};
use crate::source::disk::{self, DiskRaw};
use crate::source::mem::{self, MemRaw};
use crate::source::net::{self, NetRaw};
use crate::source::proc::{self, ProcRaw};
use crate::source::thermal;

/// One read per second: a graph of 60 s then has about 60 points.
pub const PERIOD: Duration = Duration::from_secs(1);

/// What the sampler tells the app: first the way to change its scope, then every sample.
#[derive(Clone, Debug)]
pub enum Event {
    Ready(Sender<Scope>),
    Sample(Sample),
}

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

/// Read every source now; processes only in the scope that asks for them. The timestamp is taken before the reads, and
/// the sources are read within milliseconds of each other, so it stands for all of them.
pub fn read_sample(scope: Scope) -> Sample {
    let at = Instant::now();
    let (cpu, load) = match cpu::read() {
        Some((cpu, load)) => (Some(cpu), Some(load)),
        None => (None, None),
    };
    Sample {
        at,
        cpu,
        load,
        temp: thermal::read(),
        mem: mem::read(),
        disks: disk::read(),
        net: net::read(),
        procs: (scope == Scope::WithProcesses).then(proc::read_all),
    }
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

/// The sampler thread as an Iced subscription. The thread ends when the app drops the `Sender<Scope>` it was handed.
pub fn subscription() -> Subscription<Event> {
    Subscription::run(stream)
}

fn stream() -> impl Stream<Item = Event> {
    iced::stream::channel(8, async |mut output| {
        let (scope_tx, scope_rx) = mpsc::channel();
        let (sample_tx, mut sample_rx) = iced::futures::channel::mpsc::unbounded();
        std::thread::spawn(move || {
            run(
                scope_rx,
                move |sample| {
                    let _ = sample_tx.unbounded_send(sample);
                },
                read_sample,
                PERIOD,
            )
        });
        let _ = output.send(Event::Ready(scope_tx)).await;
        while let Some(sample) = sample_rx.next().await {
            if output.send(Event::Sample(sample)).await.is_err() {
                break;
            }
        }
    })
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

    #[test]
    fn read_sample_reads_processes_only_with_that_scope() {
        assert!(read_sample(Scope::Overview).procs.is_none());
        let with = read_sample(Scope::WithProcesses);
        assert!(with.procs.unwrap().iter().any(|p| p.pid == std::process::id()));
    }

    #[test]
    fn read_sample_of_this_machine_has_cpu_and_memory() {
        let s = read_sample(Scope::Overview);
        assert!(s.cpu.is_some() && s.mem.is_some() && s.load.is_some());
    }
}
