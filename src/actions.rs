//! End or kill a process, only if it is still the one the user chose.

use rustix::io::Errno;
use rustix::process::Pid;

use crate::source::proc::read_start_ticks;

/// What to send: End asks the process to close (SIGTERM), Kill closes it at once (SIGKILL).
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Signal {
    Term,
    Kill,
}

impl Signal {
    pub fn raw(self) -> rustix::process::Signal {
        match self {
            Signal::Term => rustix::process::Signal::TERM,
            Signal::Kill => rustix::process::Signal::KILL,
        }
    }
}

/// Why an action did not happen, in terms the person can act on.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum ActionError {
    NoPermission { owner: String },
    Gone,
    Other(String),
}

/// The text of the dialog for an error.
pub fn message(error: &ActionError) -> String {
    match error {
        ActionError::NoPermission { owner } => {
            format!("You do not have permission: this process belongs to {owner}")
        }
        ActionError::Gone => "The process already ended".into(),
        ActionError::Other(reason) => format!("The signal could not be sent: {reason}"),
    }
}

/// Turn what the system answered into an error the person can read.
pub fn classify(errno: Errno, owner: &str) -> ActionError {
    match errno {
        Errno::PERM => ActionError::NoPermission { owner: owner.into() },
        Errno::SRCH => ActionError::Gone,
        other => ActionError::Other(other.to_string()),
    }
}

/// Send `signal` to the process `key` (PID and start time) if it is still that process. The start time is read right
/// before sending: if it changed or the PID is gone, the PID now belongs to another process or to none, and nothing is
/// sent. PID 0 and PIDs that do not fit a `pid_t` are never signalled, since the kernel would read them as a group.
pub fn send_with(
    signal: Signal,
    key: (u32, u64),
    owner: &str,
    start_of: impl Fn(u32) -> Option<u64>,
    kill: impl Fn(u32, Signal) -> Result<(), Errno>,
) -> Result<(), ActionError> {
    let (pid, start) = key;
    if pid == 0 || pid > i32::MAX as u32 || start_of(pid) != Some(start) {
        return Err(ActionError::Gone);
    }
    kill(pid, signal).map_err(|errno| classify(errno, owner))
}

/// The real thing: reads the start time from `/proc` and signals with `kill(2)`.
pub fn send(signal: Signal, key: (u32, u64), owner: &str) -> Result<(), ActionError> {
    send_with(signal, key, owner, read_start_ticks, |pid, signal| {
        let pid = Pid::from_raw(pid as i32).ok_or(Errno::SRCH)?;
        rustix::process::kill_process(pid, signal.raw())
    })
}

#[cfg(test)]
mod tests {
    use super::*;
    use rustix::io::Errno;
    use std::cell::Cell;

    #[test]
    fn send_to_a_pid_with_a_different_start_time_is_gone_and_sends_nothing() {
        let sent = Cell::new(false);
        let result = send_with(
            Signal::Term,
            (7, 10),
            "root",
            |_| Some(99),
            |_, _| {
                sent.set(true);
                Ok(())
            },
        );
        assert_eq!(result, Err(ActionError::Gone));
        assert!(!sent.get(), "a signal went to a process that was not the chosen one");
    }

    #[test]
    fn send_to_a_pid_that_no_longer_exists_is_gone() {
        let result = send_with(Signal::Kill, (7, 10), "root", |_| None, |_, _| Ok(()));
        assert_eq!(result, Err(ActionError::Gone));
    }

    #[test]
    fn send_to_the_same_process_sends_the_chosen_signal() {
        let got = Cell::new(None);
        let result = send_with(
            Signal::Kill,
            (7, 10),
            "root",
            |_| Some(10),
            |pid, sig| {
                got.set(Some((pid, sig)));
                Ok(())
            },
        );
        assert_eq!(result, Ok(()));
        assert_eq!(got.get(), Some((7, Signal::Kill)));
    }

    #[test]
    fn send_reports_what_the_system_refused() {
        let result = send_with(Signal::Term, (1, 1), "root", |_| Some(1), |_, _| Err(Errno::PERM));
        assert_eq!(result, Err(ActionError::NoPermission { owner: "root".into() }));
    }

    #[test]
    fn classify_eperm_names_the_owner() {
        let e = classify(Errno::PERM, "root");
        assert_eq!(message(&e), "You do not have permission: this process belongs to root");
    }

    #[test]
    fn classify_esrch_is_gone() {
        assert_eq!(message(&classify(Errno::SRCH, "root")), "The process already ended");
    }

    #[test]
    fn classify_anything_else_keeps_the_reason() {
        let e = classify(Errno::INVAL, "root");
        assert!(matches!(e, ActionError::Other(_)));
        assert!(message(&e).starts_with("The signal could not be sent: "));
    }

    #[test]
    fn term_and_kill_map_to_sigterm_and_sigkill() {
        assert_eq!(Signal::Term.raw(), rustix::process::Signal::TERM);
        assert_eq!(Signal::Kill.raw(), rustix::process::Signal::KILL);
    }

    #[test]
    fn pid_zero_and_out_of_range_are_never_signalled() {
        // pid 0 would signal the caller's whole process group, a negative pid a whole group
        let sent = Cell::new(false);
        for pid in [0, u32::MAX] {
            let r = send_with(
                Signal::Kill,
                (pid, 5),
                "x",
                |_| Some(5),
                |_, _| {
                    sent.set(true);
                    Ok(())
                },
            );
            assert_eq!(r, Err(ActionError::Gone));
        }
        assert!(!sent.get());
    }

    #[test]
    fn send_for_real_ends_only_the_process_with_the_right_start_time() {
        let mut child = std::process::Command::new("sleep").arg("60").spawn().unwrap();
        let pid = child.id();
        let start = read_start_ticks(pid).unwrap();
        // the wrong start time: it is "another process", so the child must survive
        assert_eq!(send(Signal::Kill, (pid, start + 1), "me"), Err(ActionError::Gone));
        assert!(
            child.try_wait().unwrap().is_none(),
            "the child was signalled with the wrong start time"
        );
        assert_eq!(send(Signal::Term, (pid, start), "me"), Ok(()));
        let status = child.wait().unwrap();
        assert!(!status.success());
    }
}
