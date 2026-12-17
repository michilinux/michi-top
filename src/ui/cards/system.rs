use iced::widget::{column, container, row, text};
use iced::{Border, Element, Length, border};

use crate::app::Message;
use crate::model::Model;
use crate::ui::cards::NONE;
use crate::ui::format::uptime;
use crate::ui::icons::{Icon, icon};
use crate::ui::theme::{CARD_R, Palette, UI_FONT, UI_FONT_MEDIUM, hairline};

/// One fact of the machine on one line: a muted label, then its value.
fn fact<'a>(label: &'static str, value: Option<&str>, p: &Palette) -> Element<'a, Message> {
    row![
        text(label).size(13).font(UI_FONT).color(p.muted),
        text(value.unwrap_or(NONE).to_string())
            .size(14)
            .font(UI_FONT)
            .color(p.text),
    ]
    .spacing(8)
    .align_y(iced::Alignment::Center)
    .width(Length::FillPortion(1))
    .into()
}

/// System: what the machine is. The only card without a metric colour, on the plain surface.
pub fn view<'a>(m: &'a Model, p: &Palette) -> Element<'a, Message> {
    let s = &m.system;
    let heading = row![
        icon(Icon::System, 19.0, p.muted),
        text("System").size(16).font(UI_FONT_MEDIUM).color(p.text)
    ]
    .spacing(8)
    .align_y(iced::Alignment::Center);
    let cores = match (s.cores, s.threads) {
        (Some(c), Some(t)) => Some(format!("{c} cores / {t} threads")),
        (None, Some(t)) => Some(format!("{t} threads")),
        _ => None,
    };
    let uptime = s.uptime.map(uptime);
    let facts = column![
        row![
            fact("Host", s.host.as_deref(), p),
            fact("Arch", Some(s.arch), p),
            fact("Uptime", uptime.as_deref(), p)
        ]
        .spacing(16),
        row![
            fact("System", s.os.as_deref(), p),
            fact("Kernel", s.kernel.as_deref(), p)
        ]
        .spacing(16),
        row![
            fact("Processor", s.cpu.as_deref(), p),
            fact("Cores", cores.as_deref(), p)
        ]
        .spacing(16),
    ]
    .spacing(6);
    let (background, border_color) = (p.surface, hairline());
    container(column![heading, facts].spacing(8))
        .padding(14)
        .width(Length::Fill)
        .style(move |_| container::Style {
            background: Some(background.into()),
            border: Border {
                color: border_color,
                width: 1.0,
                radius: border::radius(CARD_R),
            },
            ..container::Style::default()
        })
        .into()
}
