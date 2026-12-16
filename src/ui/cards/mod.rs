//! The four cards of the Performance view.

use iced::widget::{column, container, text};
use iced::{Border, Element, Length, border};

use crate::app::Message;
use crate::model::Model;
use crate::ui::theme::{DATA_FONT, Palette};

mod cpu;
mod disk;
mod mem;
mod net;

/// Four cards at once, two by two, as btop shows the whole machine at a glance.
pub fn view<'a>(model: &'a Model, p: &Palette) -> Element<'a, Message> {
    let top = iced::widget::row![cpu::view(model, p), mem::view(model, p)]
        .spacing(12)
        .height(Length::FillPortion(1));
    let bottom = iced::widget::row![disk::view(model, p), net::view(model, p)]
        .spacing(12)
        .height(Length::FillPortion(1));
    column![top, bottom].spacing(12).padding(12).into()
}

/// The frame every card shares: a title, then its content, on the surface colour with a 1px border.
fn card<'a>(title: &'a str, content: Element<'a, Message>, p: &Palette) -> Element<'a, Message> {
    let p = *p;
    container(column![text(title).size(12).color(p.text_secondary), content].spacing(8))
        .padding(14)
        .width(Length::Fill)
        .height(Length::Fill)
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
