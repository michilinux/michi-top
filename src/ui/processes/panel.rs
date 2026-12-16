//! The side panel of the selected process: who owns it, what state it is in, what started it, its children and its use.

use iced::widget::{column, container, scrollable, text};
use iced::{Border, Element, Length, border};

use crate::app::Message;
use crate::ui::format::bytes;
use crate::ui::processes::{ProcView, State, children, find, parent_of, state_text};
use crate::ui::theme::{DATA_FONT, Palette};

pub const WIDTH: f32 = 300.0;

fn field<'a>(label: &'static str, value: String, p: &Palette) -> Element<'a, Message> {
    column![
        text(label).size(11).color(p.text_secondary),
        text(value).size(13).font(DATA_FONT).color(p.text),
    ]
    .spacing(2)
    .into()
}

/// The panel for the selected process, or a hint when none is selected or the process has already ended.
pub fn view<'a>(state: &'a State, all: &'a [ProcView], p: &Palette) -> Element<'a, Message> {
    let pal = *p;
    let body: Element<'a, Message> = match state.selected.and_then(|key| find(all, key).map(|r| (key, r))) {
        None => {
            let hint = if state.selected.is_some() {
                "This process already ended."
            } else {
                "Select a process to see its details."
            };
            text(hint).size(13).color(p.text_secondary).into()
        }
        Some((key, r)) => {
            let owner = state.owner.as_ref().map(|(_, n)| n.clone()).unwrap_or_default();
            let started_by = match parent_of(all, key) {
                Some(parent) => format!("{} ({})", parent.name, parent.pid),
                None => "Nothing listed".into(),
            };
            let kids = children(all, key);
            let kids_text = if kids.is_empty() {
                "None".into()
            } else {
                kids.iter()
                    .map(|k| format!("{} ({})", k.name, k.pid))
                    .collect::<Vec<_>>()
                    .join("\n")
            };
            column![
                text(r.name.clone()).size(16).color(p.text),
                field("PID", r.pid.to_string(), p),
                field("Owner", owner, p),
                field("State", state_text(r.state).into(), p),
                field("Started by", started_by, p),
                field("Use", format!("{:.1}% CPU, {}", r.cpu, bytes(r.mem)), p),
                field("Children", kids_text, p),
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
