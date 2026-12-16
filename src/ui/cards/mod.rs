//! The four cards of the Performance view.

use iced::widget::{Space, column, container, row, text};
use iced::{Border, Element, Length, border};

use crate::app::Message;
use crate::model::Model;
use crate::ui::theme::{DATA_FONT, Metric, Palette, UI_FONT};

mod cpu;
mod disk;
mod mem;
mod net;

/// Four full-width rows, top to bottom: CPU, memory and network share the free height equally, disks takes what its
/// rows need. A wide row gives the 60 s graph room, and the secondary data sits beside it instead of under it.
pub fn view<'a>(model: &'a Model, p: &Palette) -> Element<'a, Message> {
    let fill = |e: Element<'a, Message>| container(e).height(Length::FillPortion(1));
    column![
        fill(cpu::view(model, p)),
        fill(mem::view(model, p)),
        fill(net::view(model, p)),
        disk::view(model, p),
    ]
    .spacing(12)
    .padding(12)
    .into()
}

/// The small uppercase label of a row.
pub fn row_label(name: &str) -> String {
    name.to_uppercase()
}

/// The width of the figures on the left of a row.
pub const FIGURES_W: f32 = 260.0;

/// A row: a label with a dot in the metric's colour and the figures on the left, the graph filling the rest.
#[allow(dead_code)] // the rows adopt it in the next task, which removes this
pub fn metric_row<'a>(
    label: &str,
    metric: Metric,
    figures: Element<'a, Message>,
    graph: Element<'a, Message>,
    p: &Palette,
) -> Element<'a, Message> {
    let color = p.metric(metric);
    let dot = container(Space::new())
        .width(Length::Fixed(8.0))
        .height(Length::Fixed(8.0))
        .style(move |_| container::Style {
            background: Some(color.into()),
            border: border::rounded(4),
            ..container::Style::default()
        });
    let heading = row![
        dot,
        text(row_label(label)).size(11).font(UI_FONT).color(p.text_secondary)
    ]
    .spacing(6)
    .align_y(iced::Alignment::Center);
    let left = column![heading, figures].spacing(8).width(Length::Fixed(FIGURES_W));
    frame(row![left, graph].spacing(16).into(), Length::Fill, p)
}

/// The frame every card shares: a title, then its content, on the surface colour with a 1px border.
fn card<'a>(title: &'a str, content: Element<'a, Message>, p: &Palette) -> Element<'a, Message> {
    frame(
        column![text(title).size(12).color(p.text_secondary), content]
            .spacing(8)
            .into(),
        Length::Fill,
        p,
    )
}

/// The surface with a 1 px border that every row sits on, of the given height.
pub fn frame<'a>(content: Element<'a, Message>, height: Length, p: &Palette) -> Element<'a, Message> {
    let p = *p;
    container(content)
        .padding(14)
        .width(Length::Fill)
        .height(height)
        .style(move |_| container::Style {
            background: Some(p.surface.into()),
            border: Border {
                color: p.border,
                width: 1.0,
                radius: border::radius(0),
            },
            ..container::Style::default()
        })
        .into()
}

/// A number worth reading at a glance, in the data font.
fn big<'a>(value: String, p: &Palette) -> iced::widget::Text<'a> {
    text(value).size(26).font(DATA_FONT).color(p.text)
}

/// Secondary data, smaller and dimmer.
fn small<'a>(value: String, p: &Palette) -> iced::widget::Text<'a> {
    text(value).size(12).font(DATA_FONT).color(p.text_secondary)
}

/// What a card shows while its source has no value: a dash, never a zero.
const NONE: &str = "–";

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn label_is_uppercase_for_every_row() {
        assert_eq!(row_label("Memory"), "MEMORY");
        assert_eq!(row_label("CPU"), "CPU");
        assert_eq!(row_label(""), "");
    }
}
