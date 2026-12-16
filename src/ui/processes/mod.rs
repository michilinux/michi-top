//! The Processes view: a sortable, searchable table and a panel for the selected process.

use std::cmp::Ordering;

pub use crate::model::ProcView;

pub mod dialog;
pub mod panel;
pub mod table;

use iced::widget::{column, container, row, text_input};
use iced::{Element, Length};

use crate::app::Message;
use crate::ui::icons::{Icon, icon};
use crate::ui::theme::{FIELD_R, Palette, hairline, tint};

/// Everything the view remembers between refreshes: what the user asked for, and the rows that follow from it.
pub struct State {
    pub query: String,
    pub col: Col,
    pub descending: bool,
    /// The selected process by key, not by row, so it stays on the same process however the rows move.
    pub selected: Option<(u32, u64)>,
    /// The owner of the selected process, read once per selection and not on every redraw: (uid, name).
    pub owner: Option<(u32, String)>,
    /// How far the table is scrolled and how tall it is, to build only the rows in view.
    pub offset: f32,
    pub viewport: f32,
    /// The rows after sorting and searching.
    pub shown: Vec<ProcView>,
}

impl Default for State {
    fn default() -> State {
        State {
            query: String::new(),
            col: Col::Cpu,
            descending: true,
            selected: None,
            owner: None,
            offset: 0.0,
            viewport: 0.0,
            shown: Vec::new(),
        }
    }
}

#[derive(Clone, Debug)]
pub enum Msg {
    Query(String),
    SortBy(Col),
    Select((u32, u64)),
    /// Close the panel: nothing is selected any more.
    Close,
    Scrolled {
        offset: f32,
        height: f32,
    },
}

impl State {
    pub fn update(&mut self, msg: Msg) {
        match msg {
            Msg::Query(q) => {
                self.query = q;
                self.offset = 0.0;
            }
            // the same column flips the direction; a new one starts with the biggest first, except names (A to Z)
            Msg::SortBy(col) if col == self.col => self.descending = !self.descending,
            Msg::SortBy(col) => {
                self.col = col;
                self.descending = col != Col::Name;
            }
            Msg::Select(key) => self.selected = Some(key),
            Msg::Close => {
                self.selected = None;
                self.owner = None;
            }
            Msg::Scrolled { offset, height } => {
                self.offset = offset;
                self.viewport = height;
            }
        }
    }

    /// Rebuild the rows to show from the latest processes.
    pub fn refresh(&mut self, procs: &[ProcView]) {
        let mut rows: Vec<ProcView> = filter(procs, &self.query).into_iter().cloned().collect();
        sort(&mut rows, self.col, self.descending);
        self.shown = rows;
        // a process that is no longer listed has ended, and its panel closes; an empty listing says nothing about it
        // (a sample taken before the sampler switched scope lists no processes at all)
        if !procs.is_empty() && self.selected.is_some_and(|key| find(procs, key).is_none()) {
            self.selected = None;
        }
        let uid = self.selected.and_then(|key| find(procs, key)).map(|r| r.uid);
        if uid != self.owner.as_ref().map(|(u, _)| *u) {
            self.owner = uid.map(|u| (u, crate::source::users::owner(u)));
        }
    }
}

/// The search field: a 36 px rounded box with a magnifier on its left. There is no shortcut badge, since the app has no
/// shortcut to focus it.
fn search_field<'a>(state: &'a State, p: &Palette) -> Element<'a, Message> {
    let p = *p;
    let input = text_input("Search by name or PID", &state.query)
        .on_input(|q| Message::Processes(Msg::Query(q)))
        .padding(0)
        .size(14)
        .style(move |_, _| text_input::Style {
            background: iced::Color::TRANSPARENT.into(),
            border: iced::Border::default(),
            icon: p.muted,
            placeholder: p.muted,
            value: p.text,
            selection: tint(p.accent, 0.35),
        });
    container(
        row![icon(Icon::Search, 16.0, p.muted), input]
            .spacing(10)
            .align_y(iced::Alignment::Center),
    )
    .height(Length::Fixed(36.0))
    .padding([0, 12])
    .align_y(iced::Alignment::Center)
    .style(move |_| container::Style {
        background: Some(p.field.into()),
        border: iced::Border {
            color: hairline(),
            width: 1.0,
            radius: iced::border::radius(FIELD_R),
        },
        ..container::Style::default()
    })
    .into()
}

/// Whether the panel is drawn: only for a selected process that is still listed.
pub fn panel_open(state: &State, all: &[ProcView]) -> bool {
    state.selected.is_some_and(|key| find(all, key).is_some())
}

/// The whole view: a search field above the table, and the panel beside it while a process is selected.
pub fn view<'a>(state: &'a State, all: &'a [ProcView], p: &Palette) -> Element<'a, Message> {
    let search = search_field(state, p);
    let body = column![search, table::view(state, p)].spacing(8).width(Length::Fill);
    let mut page = row![body].spacing(12).padding(12);
    if panel_open(state, all) {
        page = page.push(panel::view(state, all, p));
    }
    page.into()
}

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

/// What started the process: the one whose PID is its parent PID, if that one is still listed.
pub fn parent_of(rows: &[ProcView], of: (u32, u64)) -> Option<&ProcView> {
    let ppid = find(rows, of)?.ppid;
    rows.iter().find(|r| r.pid == ppid && r.key != of)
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
    fn close_clears_the_selection_and_its_owner() {
        let mut s = State::default();
        let rows = vec![row(1, 1, "a", 1.0, 0)];
        s.update(Msg::Select((1, 1)));
        s.refresh(&rows);
        assert!(s.owner.is_some());
        s.update(Msg::Close);
        assert_eq!((s.selected, s.owner.is_none()), (None, true));
    }

    #[test]
    fn the_panel_is_closed_without_a_selection() {
        let s = State::default();
        assert!(!panel_open(&s, &[row(1, 1, "a", 0.0, 0)]));
    }

    #[test]
    fn the_panel_closes_when_the_selected_process_ends() {
        let mut s = State::default();
        s.update(Msg::Select((1, 1)));
        s.refresh(&[row(1, 1, "a", 0.0, 0), row(2, 1, "b", 0.0, 0)]);
        assert!(panel_open(&s, &[row(1, 1, "a", 0.0, 0)]));
        let later = [row(2, 1, "b", 0.0, 0)];
        s.refresh(&later);
        assert_eq!(s.selected, None);
        assert!(!panel_open(&s, &later));
    }

    #[test]
    fn the_panel_stays_open_for_a_listed_process() {
        let mut s = State::default();
        let rows = [row(1, 1, "a", 0.0, 0)];
        s.update(Msg::Select((1, 1)));
        s.refresh(&rows);
        assert!(panel_open(&s, &rows));
    }

    #[test]
    fn an_empty_listing_does_not_clear_the_selection() {
        // a sample taken before the sampler switched scope lists nothing; that is not "the process ended"
        let mut s = State::default();
        s.update(Msg::Select((1, 1)));
        s.refresh(&[]);
        assert_eq!(s.selected, Some((1, 1)));
    }

    #[test]
    fn the_parent_is_found_by_pid_and_pid_zero_has_none() {
        let rows = vec![row(1, 1, "init", 0.0, 0), row(5, 1, "a", 0.0, 1)];
        assert_eq!(parent_of(&rows, (5, 1)).map(|r| r.pid), Some(1));
        assert!(parent_of(&rows, (1, 1)).is_none());
        // the parent already ended (its pid is no longer listed)
        let orphan = vec![row(9, 1, "x", 0.0, 77)];
        assert!(parent_of(&orphan, (9, 1)).is_none());
        assert!(parent_of(&orphan, (404, 1)).is_none());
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
    fn the_selection_stays_on_the_same_process_across_refreshes_and_sorting() {
        let mut s = State::default();
        let rows = vec![row(1, 1, "a", 1.0, 0), row(2, 1, "b", 9.0, 0)];
        s.refresh(&rows);
        s.update(Msg::Select((1, 1)));
        // the rows reorder and a new one appears: the selection is still pid 1
        let later = vec![row(3, 1, "c", 99.0, 0), row(2, 1, "b", 9.0, 0), row(1, 1, "a", 0.5, 0)];
        s.refresh(&later);
        assert_eq!(s.shown.iter().map(|r| r.pid).collect::<Vec<_>>(), [3, 2, 1]);
        assert_eq!(s.selected, Some((1, 1)));
        s.update(Msg::SortBy(Col::Name));
        s.refresh(&later);
        assert_eq!(s.shown[0].pid, 1);
        assert_eq!(s.selected, Some((1, 1)));
    }

    #[test]
    fn choosing_the_same_column_flips_the_direction_and_a_new_one_starts_descending_for_numbers() {
        let mut s = State::default();
        assert_eq!((s.col, s.descending), (Col::Cpu, true));
        s.update(Msg::SortBy(Col::Cpu));
        assert!(!s.descending);
        s.update(Msg::SortBy(Col::Name));
        assert_eq!((s.col, s.descending), (Col::Name, false));
        s.update(Msg::SortBy(Col::Memory));
        assert_eq!((s.col, s.descending), (Col::Memory, true));
    }

    #[test]
    fn searching_narrows_what_is_shown_and_scrolls_back_to_the_top() {
        let mut s = State::default();
        let rows = vec![row(1, 1, "alpha", 1.0, 0), row(2, 1, "beta", 9.0, 0)];
        s.update(Msg::Scrolled {
            offset: 500.0,
            height: 200.0,
        });
        s.update(Msg::Query("alp".into()));
        s.refresh(&rows);
        assert_eq!(s.shown.len(), 1);
        assert_eq!(s.offset, 0.0);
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
