//! The side panel of the selected process: who owns it, what state it is in, what started it, its children and its use.

use iced::alignment::Horizontal;
use iced::widget::text::Wrapping;
use iced::widget::{Space, button, column, container, row, scrollable, text};
use iced::{Border, Element, Length, border};

use crate::actions::Signal;
use crate::app::Message;
use crate::ui::format::bytes;
use crate::ui::processes::{Msg, ProcView, State, children, find, parent_of, state_text};
use crate::ui::theme::{DATA_FONT, Palette, UI_FONT};

pub const WIDTH: f32 = 260.0;

fn field<'a>(label: &'static str, value: String, p: &Palette) -> Element<'a, Message> {
    column![
        text(label).size(11).font(UI_FONT).color(p.text_secondary),
        text(value).size(13).font(DATA_FONT).color(p.text),
    ]
    .spacing(2)
    .into()
}

/// A button that acts at once, with one static line under it saying what it does. There is no confirmation: choosing a
/// process and ending it is a deliberate act.
fn action<'a>(
    label: &'static str,
    hint: &'static str,
    signal: Signal,
    danger: bool,
    p: &Palette,
) -> Element<'a, Message> {
    let p = *p;
    let color = if danger { p.error } else { p.text };
    column![
        button(
            text(label)
                .size(13)
                .font(UI_FONT)
                .color(color)
                .width(Length::Fill)
                .align_x(Horizontal::Center)
        )
        .on_press(Message::Act(signal))
        .padding([6, 14])
        .width(Length::Fill)
        .style(move |_, status| button::Style {
            background: Some(
                if status == button::Status::Hovered {
                    p.active
                } else {
                    p.elevated
                }
                .into()
            ),
            text_color: color,
            border: Border {
                color: p.border,
                width: 1.0,
                radius: border::radius(0),
            },
            ..button::Style::default()
        }),
        text(hint).size(11).font(UI_FONT).color(p.text_secondary),
    ]
    .spacing(4)
    .into()
}

/// The children as one `name (pid)` per line, or `None` when there are no children.
pub fn children_text(kids: &[&ProcView]) -> String {
    if kids.is_empty() {
        "None".into()
    } else {
        kids.iter()
            .map(|k| format!("{} ({})", k.name, k.pid))
            .collect::<Vec<_>>()
            .join("\n")
    }
}

/// A 1 px line between the groups of the panel.
fn separator<'a>(p: &Palette) -> Element<'a, Message> {
    let color = p.border;
    container(Space::new())
        .width(Length::Fill)
        .height(Length::Fixed(1.0))
        .style(move |_| container::Style {
            background: Some(color.into()),
            ..container::Style::default()
        })
        .into()
}

/// The name, `PID n` under it, and a button that closes the panel.
fn header<'a>(r: &ProcView, p: &Palette) -> Element<'a, Message> {
    let p = *p;
    let close = button(text("×").size(18).font(UI_FONT).color(p.text_secondary))
        .on_press(Message::Processes(Msg::Close))
        .padding([0, 8])
        .style(move |_, status| button::Style {
            background: (status == button::Status::Hovered).then(|| p.active.into()),
            text_color: p.text_secondary,
            ..button::Style::default()
        });
    row![
        column![
            text(r.name.clone())
                .size(16)
                .font(UI_FONT)
                .color(p.text)
                .wrapping(Wrapping::None),
            text(format!("PID {}", r.pid))
                .size(12)
                .font(DATA_FONT)
                .color(p.text_secondary),
        ]
        .spacing(2)
        .width(Length::Fill),
        close,
    ]
    .align_y(iced::Alignment::Start)
    .into()
}

/// The panel of the selected process. It is drawn only while that process is selected and listed.
pub fn view<'a>(state: &'a State, all: &'a [ProcView], p: &Palette) -> Element<'a, Message> {
    let pal = *p;
    let body: Element<'a, Message> = match state.selected.and_then(|key| find(all, key).map(|r| (key, r))) {
        None => Space::new().into(),
        Some((key, r)) => {
            let owner = state.owner.as_ref().map(|(_, n)| n.clone()).unwrap_or_default();
            let started_by = match parent_of(all, key) {
                Some(parent) => format!("{} ({})", parent.name, parent.pid),
                None => "Nothing listed".into(),
            };
            column![
                header(r, p),
                separator(p),
                field("Owner", owner, p),
                field("State", state_text(r.state).into(), p),
                separator(p),
                field("Started by", started_by, p),
                field("Children", children_text(&children(all, key)), p),
                separator(p),
                field("Use", format!("{:.1}% CPU, {}", r.cpu, bytes(r.mem)), p),
                separator(p),
                action("End", "Asks the process to close", Signal::Term, false, p),
                action("Kill", "Closes it at once, without saving", Signal::Kill, true, p),
            ]
            .spacing(12)
            .into()
        }
    };
    container(scrollable(body))
        .padding(14)
        .width(Length::Fixed(WIDTH))
        .height(Length::Fill)
        .style(move |_| container::Style {
            background: Some(pal.surface.into()),
            border: Border {
                color: pal.border,
                width: 1.0,
                radius: border::radius(0),
            },
            ..container::Style::default()
        })
        .into()
}

#[cfg(test)]
mod tests {
    use super::*;

    fn row(pid: u32, name: &str) -> ProcView {
        ProcView {
            key: (pid, 1),
            pid,
            name: name.into(),
            cpu: 0.0,
            mem: 0,
            state: 'S',
            uid: 0,
            ppid: 1,
        }
    }

    #[test]
    fn children_text_lists_name_and_pid_one_per_line_and_none_when_empty() {
        assert_eq!(children_text(&[]), "None");
        let (a, b) = (row(5, "bash"), row(6, "zsh"));
        assert_eq!(children_text(&[&a, &b]), "bash (5)\nzsh (6)");
    }
}
