//! The dialog for an error that stops an action. Like the editor's close dialog, it sits over the window and is closed
//! by its button, by Esc or by a click outside, because a notice inside the panel went unseen.

use iced::widget::{Space, button, column, container, mouse_area, opaque, row, stack, text};
use iced::{Border, Element, Length, border};

use crate::app::Message;
use crate::ui::theme::Palette;

const WIDTH: f32 = 420.0;

pub fn view<'a>(message: &'a str, p: &Palette) -> Element<'a, Message> {
    let p = *p;
    let close = button(text("Close").size(14).color(iced::Color::BLACK))
        .padding([6, 14])
        .on_press(Message::DismissError)
        .style(move |_, _| button::Style {
            background: Some(p.accent.into()),
            text_color: iced::Color::BLACK,
            border: Border {
                color: p.border,
                ..border::rounded(0)
            },
            ..button::Style::default()
        });
    let panel = container(
        column![
            text(message).size(15).color(p.text),
            row![Space::new().width(Length::Fill), close],
        ]
        .spacing(20),
    )
    .width(WIDTH)
    .padding(20)
    .style(move |_| container::Style {
        background: Some(p.surface.into()),
        border: Border {
            color: p.border,
            width: 1.0,
            radius: border::radius(0),
        },
        ..container::Style::default()
    });
    let scrim = mouse_area(Space::new().width(Length::Fill).height(Length::Fill)).on_press(Message::DismissError);
    stack![opaque(scrim), container(opaque(panel)).center(Length::Fill)].into()
}
