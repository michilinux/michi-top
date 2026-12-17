//! The "About" window: the logo, the name and version, what the app is, its licence and its address. F1 opens it; its
//! button, Esc and a click outside close it, like the error dialog.

use iced::widget::svg::{self, Svg};
use iced::widget::{Space, button, column, container, mouse_area, opaque, row, stack, text};
use iced::{Alignment, Border, Element, Length, border};

use crate::app::Message;
use crate::ui::icons::{Icon, icon};
use crate::ui::theme::{CARD_R, CONTROL_R, Palette, UI_FONT_BOLD, tint};

const WIDTH: f32 = 400.0;
const REPOSITORY: &str = "github.com/michilinux/michi-top";

pub fn view<'a>(p: &Palette) -> Element<'a, Message> {
    let p = *p;
    let close = button(text("Close").size(13).color(p.text))
        .padding([6, 16])
        .on_press(Message::AboutClose)
        .style(move |_, status| button::Style {
            background: Some(
                if status == button::Status::Active {
                    p.elevated
                } else {
                    p.hover
                }
                .into(),
            ),
            text_color: p.text,
            border: border::rounded(CONTROL_R),
            ..button::Style::default()
        });
    let badge = container(
        text(format!("v{}", env!("CARGO_PKG_VERSION")))
            .size(11)
            .color(p.accent_text),
    )
    .padding([2, 8])
    .style(move |_| container::Style {
        background: Some(tint(p.accent, 0.14).into()),
        border: border::rounded(999),
        ..container::Style::default()
    });
    let title = row![text("michi-top").size(16).font(UI_FONT_BOLD).color(p.text), badge]
        .spacing(8)
        .align_y(Alignment::Center);
    let link = row![
        icon(Icon::Link, 13.0, p.muted),
        text(REPOSITORY).size(12).color(p.muted)
    ]
    .spacing(6)
    .align_y(Alignment::Center);
    let panel = container(
        column![
            Svg::new(svg::Handle::from_memory(
                include_bytes!("../../assets/logo.svg").as_slice()
            ))
            .width(44)
            .height(44),
            title,
            text("Resource monitor for CPU, memory, network, disks and processes")
                .size(13)
                .color(p.text),
            text("MIT license").size(12).color(p.text_secondary),
            link,
            Space::new().height(8.0),
            row![Space::new().width(Length::Fill), close],
        ]
        .spacing(6),
    )
    .width(WIDTH)
    .padding(20)
    .style(move |_| container::Style {
        background: Some(p.surface.into()),
        border: Border {
            color: p.border,
            width: 1.0,
            radius: border::radius(CARD_R),
        },
        ..container::Style::default()
    });
    let scrim = container(Space::new().width(Length::Fill).height(Length::Fill)).style(|_| container::Style {
        background: Some(iced::Color::from_rgba8(0, 0, 0, 0.45).into()),
        ..container::Style::default()
    });
    stack![
        opaque(mouse_area(scrim).on_press(Message::AboutClose)),
        container(opaque(panel)).center(Length::Fill)
    ]
    .into()
}
