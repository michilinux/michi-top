//! The Processes view: a sortable, searchable table and a panel for the selected process.

use std::cmp::Ordering;

pub use crate::model::ProcView;

/// The columns the table can sort by.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Col {
    Name,
    Pid,
    Cpu,
    Memory,
}

/// Order the rows by a column, ascending or descending. Equal values fall back to the PID so the order is stable from
/// one refresh to the next and rows do not jump around.
pub fn sort(rows: &mut [ProcView], col: Col, descending: bool) {
    rows.sort_by(|a, b| {
        let by_col = match col {
            Col::Name => a.name.to_lowercase().cmp(&b.name.to_lowercase()),
            Col::Pid => a.pid.cmp(&b.pid),
            Col::Cpu => a.cpu.total_cmp(&b.cpu),
            Col::Memory => a.mem.cmp(&b.mem),
        };
        let by_col = if descending { by_col.reverse() } else { by_col };
        match by_col {
            Ordering::Equal => a.pid.cmp(&b.pid),
            other => other,
        }
    });
}

/// The rows whose name contains the query (any case) or whose PID is exactly the query. A blank query keeps all.
pub fn filter<'a>(rows: &'a [ProcView], query: &str) -> Vec<&'a ProcView> {
    let query = query.trim();
    if query.is_empty() {
        return rows.iter().collect();
    }
    let lower = query.to_lowercase();
    let pid = query.parse::<u32>().ok();
    rows.iter()
        .filter(|r| r.name.to_lowercase().contains(&lower) || Some(r.pid) == pid)
        .collect()
}

/// The row with this key, if that exact process (same PID and start time) is still listed.
pub fn find(rows: &[ProcView], key: (u32, u64)) -> Option<&ProcView> {
    rows.iter().find(|r| r.key == key)
}

/// The processes whose parent PID is that of the process `of`. The parent is known by PID alone; a row of the same PID
/// but another start time is not that parent.
pub fn children(rows: &[ProcView], of: (u32, u64)) -> Vec<&ProcView> {
    if find(rows, of).is_none() {
        return Vec::new();
    }
    rows.iter().filter(|r| r.ppid == of.0 && r.key != of).collect()
}

/// What the state letter of `/proc/<pid>/stat` means to the person reading the panel.
pub fn state_text(state: char) -> &'static str {
    match state {
        'R' => "Running",
        'S' | 'I' => "Waiting",
        'T' | 't' => "Stopped",
        'D' => "Waiting on disk: it will not respond to signals until the disk answers",
        'Z' => "Zombie: it already ended and waits for its parent; it cannot be killed",
        _ => "Unknown",
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn row(pid: u32, start: u64, name: &str, cpu: f32, ppid: u32) -> ProcView {
        ProcView {
            key: (pid, start),
            pid,
            name: name.into(),
            cpu,
            mem: 0,
            state: 'S',
            uid: 0,
            ppid,
        }
    }

    #[test]
    fn sort_by_cpu_descending_breaks_ties_by_pid() {
        let mut rows = vec![
            row(30, 1, "c", 5.0, 1),
            row(10, 1, "a", 5.0, 1),
            row(20, 1, "b", 9.0, 1),
        ];
        sort(&mut rows, Col::Cpu, true);
        assert_eq!(rows.iter().map(|r| r.pid).collect::<Vec<_>>(), [20, 10, 30]);
        sort(&mut rows, Col::Cpu, false);
        assert_eq!(rows.iter().map(|r| r.pid).collect::<Vec<_>>(), [10, 30, 20]);
    }

    #[test]
    fn sort_by_name_ignores_case_and_survives_nan() {
        let mut rows = vec![row(1, 1, "b", f32::NAN, 1), row(2, 1, "A", 1.0, 1)];
        sort(&mut rows, Col::Name, false);
        assert_eq!(rows[0].pid, 2);
        sort(&mut rows, Col::Cpu, true);
        assert_eq!(rows.len(), 2);
    }

    #[test]
    fn filter_matches_name_ignoring_case_and_pid() {
        let rows = vec![
            row(10, 1, "Firefox", 0.0, 1),
            row(20, 1, "fire-helper", 0.0, 1),
            row(1234, 1, "sshd", 0.0, 1),
        ];
        assert_eq!(filter(&rows, "FIRE").len(), 2);
        assert_eq!(filter(&rows, "1234")[0].name, "sshd");
        assert_eq!(filter(&rows, "123").len(), 0, "a pid matches only exactly");
        assert_eq!(filter(&rows, "  ").len(), 3, "a blank query shows everything");
        assert_eq!(filter(&rows, "zzz").len(), 0);
    }

    #[test]
    fn children_follow_the_parent_pid_only() {
        let rows = vec![
            row(1, 1, "init", 0.0, 0),
            row(5, 1, "a", 0.0, 1),
            row(6, 1, "b", 0.0, 5),
            row(7, 1, "c", 0.0, 1),
        ];
        let kids: Vec<u32> = children(&rows, (1, 1)).iter().map(|r| r.pid).collect();
        assert_eq!(kids, [5, 7]);
        assert!(children(&rows, (6, 1)).is_empty());
        // a parent of the same pid but another start time is another process: it has no children here
        assert!(children(&rows, (1, 99)).is_empty());
    }

    #[test]
    fn a_reused_pid_is_a_different_process() {
        let (a, b) = (row(7, 10, "old", 0.0, 1), row(7, 99, "new", 0.0, 1));
        assert_ne!(a.key, b.key);
        assert!(find(std::slice::from_ref(&b), a.key).is_none());
        assert_eq!(
            find(&[a.clone(), b.clone()], b.key).map(|r| r.name.as_str()),
            Some("new")
        );
    }

    #[test]
    fn state_text_for_disk_wait_and_zombie() {
        assert_eq!(
            state_text('D'),
            "Waiting on disk: it will not respond to signals until the disk answers"
        );
        assert_eq!(
            state_text('Z'),
            "Zombie: it already ended and waits for its parent; it cannot be killed"
        );
        assert_eq!(state_text('R'), "Running");
        assert_eq!(state_text('S'), "Waiting");
        assert_eq!(state_text('T'), "Stopped");
        assert_eq!(state_text('?'), "Unknown");
    }
}
