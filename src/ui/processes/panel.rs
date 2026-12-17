//! The inspector of the selected process: who owns it, what state it is in, what started it, its children and its use.

use iced::alignment::Horizontal;
use iced::widget::text::Wrapping;
use iced::widget::{Space, button, column, container, row, scrollable, text};
use iced::{Border, Color, Element, Length, border};

use crate::actions::Signal;
use crate::app::Message;
use crate::ui::format::bytes;
use crate::ui::icons::{Icon, icon};
use crate::ui::processes::{Msg, ProcView, State, children, find, parent_of, state_text};
use crate::ui::theme::{CARD_R, CONTROL_R, DATA_FONT, Palette, UI_FONT, UI_FONT_MEDIUM, hairline, tint};

pub const WIDTH: f32 = 260.0;

/// How a state is told apart besides its label: the colour family of its badge.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Tone {
    Good,
    Accent,
    Warn,
    Bad,
    Muted,
}

/// The short label and the tone of a state letter. The label always carries the meaning; the tone only supports it.
pub fn state_badge(state: char) -> (&'static str, Tone) {
    match state {
        'R' => ("Running", Tone::Good),
        'S' | 'I' => ("Waiting", Tone::Accent),
        'T' | 't' => ("Stopped", Tone::Warn),
        'D' => ("Waiting on disk", Tone::Warn),
        'Z' => ("Zombie", Tone::Bad),
        _ => ("Unknown", Tone::Muted),
    }
}

/// The icon that goes before the label of a state. Waiting on disk reuses the disk icon.
pub fn state_icon(state: char) -> Icon {
    match state {
        'R' => Icon::StateRunning,
        'S' | 'I' => Icon::StateWaiting,
        'T' | 't' => Icon::StateStopped,
        'D' => Icon::Disk,
        'Z' => Icon::StateZombie,
        _ => Icon::StateUnknown,
    }
}

/// The full sentence a state needs under its badge: only the two states that change what End and Kill can do.
pub fn state_note(state: char) -> Option<&'static str> {
    matches!(state, 'D' | 'Z').then(|| state_text(state))
}

fn tone_color(tone: Tone, p: &Palette) -> Color {
    match tone {
        Tone::Good => p.success,
        Tone::Accent => p.accent,
        Tone::Warn => p.warning,
        Tone::Bad => p.danger,
        Tone::Muted => p.muted,
    }
}

/// Fill, border and text of the Kill button: a faint red, so it reads as destructive without shouting.
pub fn kill_colors(p: &Palette) -> (Color, Color, Color) {
    (
        Color::from_rgba8(239, 68, 68, 0.14),
        Color::from_rgba8(239, 68, 68, 0.30),
        p.danger,
    )
}

/// A labelled value in its own darker block.
fn block<'a>(label: &'static str, value: Element<'a, Message>, p: &Palette) -> Element<'a, Message> {
    let p = *p;
    container(column![text(label).size(11).font(UI_FONT).color(p.header), value].spacing(4))
        .padding([8, 12])
        .width(Length::Fill)
        .style(move |_| container::Style {
            background: Some(p.inset.into()),
            border: border::rounded(CONTROL_R),
            ..container::Style::default()
        })
        .into()
}

fn value<'a>(v: String, p: &Palette) -> Element<'a, Message> {
    text(v).size(13).font(DATA_FONT).color(p.text).into()
}

/// The state as a small pill with its label, and the full sentence under it when the state needs one.
fn state_block<'a>(state: char, p: &Palette) -> Element<'a, Message> {
    let (label, tone) = state_badge(state);
    let color = tone_color(tone, p);
    let badge = container(
        row![
            icon(state_icon(state), 14.0, color),
            text(label).size(12).font(UI_FONT_MEDIUM).color(color)
        ]
        .spacing(6)
        .align_y(iced::Alignment::Center),
    )
    .padding([2, 8])
    .style(move |_| container::Style {
        background: Some(tint(color, 0.14).into()),
        border: border::rounded(CONTROL_R),
        ..container::Style::default()
    });
    let mut body = column![badge].spacing(6);
    if let Some(note) = state_note(state) {
        body = body.push(text(note).size(12).font(UI_FONT).color(p.muted));
    }
    block("State", body.into(), p)
}

/// A button that acts at once, with one static line under it saying what it does. There is no confirmation: choosing a
/// process and ending it is a deliberate act.
fn action<'a>(
    label: &'static str,
    hint: &'static str,
    glyph: Icon,
    signal: Signal,
    danger: bool,
    p: &Palette,
) -> Element<'a, Message> {
    let p = *p;
    let (fill, line, color) = if danger {
        kill_colors(&p)
    } else {
        (Color::from_rgb8(0x26, 0x26, 0x26), hairline(), p.text)
    };
    column![
        button(
            container(
                row![
                    icon(glyph, 15.0, color),
                    text(label).size(13).font(UI_FONT_MEDIUM).color(color)
                ]
                .spacing(7)
                .align_y(iced::Alignment::Center)
            )
            .width(Length::Fill)
            .align_x(Horizontal::Center)
        )
        .on_press(Message::Act(signal))
        .padding([7, 14])
        .width(Length::Fill)
        .style(move |_, status| {
            let hovered = status == button::Status::Hovered;
            button::Style {
                background: Some(if hovered { tint(color, 0.22) } else { fill }.into()),
                text_color: color,
                border: Border {
                    color: line,
                    width: 1.0,
                    radius: border::radius(CONTROL_R),
                },
                ..button::Style::default()
            }
        }),
        text(hint).size(11).font(UI_FONT).color(p.muted),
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

/// The process icon, the name in bold with `PID n` beside it, and a button that closes the inspector.
fn header<'a>(r: &ProcView, p: &Palette) -> Element<'a, Message> {
    let p = *p;
    let close = button(icon(Icon::Close, 16.0, p.muted))
        .on_press(Message::Processes(Msg::Close))
        .padding(6)
        .style(move |_, status| button::Style {
            background: (status == button::Status::Hovered).then(|| p.active.into()),
            text_color: p.muted,
            border: border::rounded(CONTROL_R),
            ..button::Style::default()
        });
    row![
        icon(Icon::Process, 18.0, p.accent),
        column![
            text(r.name.clone())
                .size(15)
                .font(UI_FONT_MEDIUM)
                .color(p.text)
                .wrapping(Wrapping::None),
            text(format!("PID {}", r.pid)).size(12).font(DATA_FONT).color(p.muted),
        ]
        .spacing(2)
        .width(Length::Fill),
        close,
    ]
    .spacing(10)
    .align_y(iced::Alignment::Center)
    .into()
}

/// The inspector of the selected process. It is drawn only while that process is selected and listed.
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
                block("Owner", value(owner, p), p),
                state_block(r.state, p),
                block("Started by", value(started_by, p), p),
                block("Children", value(children_text(&children(all, key)), p), p),
                block("Use", value(format!("{:.1}% CPU, {}", r.cpu, bytes(r.mem)), p), p),
                action("End", "Asks the process to close", Icon::End, Signal::Term, false, p),
                action(
                    "Kill",
                    "Closes it at once, without saving",
                    Icon::Kill,
                    Signal::Kill,
                    true,
                    p
                ),
            ]
            .spacing(10)
            .into()
        }
    };
    container(scrollable(body))
        .padding(12)
        .width(Length::Fixed(WIDTH))
        .height(Length::Fill)
        .style(move |_| container::Style {
            background: Some(pal.surface.into()),
            border: Border {
                color: hairline(),
                width: 1.0,
                radius: border::radius(CARD_R),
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
    fn state_badge_maps_each_state_to_a_short_label_and_tone() {
        assert_eq!(state_badge('R'), ("Running", Tone::Good));
        assert_eq!(state_badge('S'), ("Waiting", Tone::Accent));
        assert_eq!(state_badge('I'), ("Waiting", Tone::Accent));
        assert_eq!(state_badge('T'), ("Stopped", Tone::Warn));
        assert_eq!(state_badge('t'), ("Stopped", Tone::Warn));
        assert_eq!(state_badge('D'), ("Waiting on disk", Tone::Warn));
        assert_eq!(state_badge('Z'), ("Zombie", Tone::Bad));
        assert_eq!(state_badge('?'), ("Unknown", Tone::Muted));
    }

    #[test]
    fn every_state_has_its_icon_and_waiting_on_disk_reuses_the_disk() {
        assert_eq!(state_icon('R'), Icon::StateRunning);
        assert_eq!(state_icon('S'), Icon::StateWaiting);
        assert_eq!(state_icon('t'), Icon::StateStopped);
        assert_eq!(state_icon('D'), Icon::Disk);
        assert_eq!(state_icon('Z'), Icon::StateZombie);
        assert_eq!(state_icon('?'), Icon::StateUnknown);
    }

    #[test]
    fn disk_wait_and_zombie_keep_their_full_sentence() {
        assert_eq!(state_note('D'), Some(state_text('D')));
        assert_eq!(state_note('Z'), Some(state_text('Z')));
        assert!(state_note('Z').unwrap().contains("cannot be killed"));
        for s in ['R', 'S', 'I', 'T', 't', '?'] {
            assert_eq!(state_note(s), None);
        }
    }

    #[test]
    fn tone_colours_are_never_the_only_signal() {
        // every badge carries a text label, so colour is never the only way to tell the states apart
        for s in ['R', 'S', 'T', 'D', 'Z', '?'] {
            assert!(!state_badge(s).0.is_empty());
        }
        let p = Palette::dark();
        assert_ne!(tone_color(Tone::Good, &p), tone_color(Tone::Bad, &p));
        assert_ne!(tone_color(Tone::Warn, &p), tone_color(Tone::Bad, &p));
    }

    #[test]
    fn kill_uses_the_destructive_colours() {
        let p = Palette::dark();
        let (fill, line, text) = kill_colors(&p);
        assert_eq!(fill, Color::from_rgba8(239, 68, 68, 0.14));
        assert_eq!(line, Color::from_rgba8(239, 68, 68, 0.30));
        assert_eq!(text, p.danger);
    }

    #[test]
    fn children_text_lists_name_and_pid_one_per_line_and_none_when_empty() {
        assert_eq!(children_text(&[]), "None");
        let (a, b) = (row(5, "bash"), row(6, "zsh"));
        assert_eq!(children_text(&[&a, &b]), "bash (5)\nzsh (6)");
    }
}
