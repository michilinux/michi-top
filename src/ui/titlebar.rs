//! The window's own title bar: the view selector on the left, the window controls on the right.

use iced::widget::{Space, Svg, button, column, container, mouse_area, row, svg, text};
use iced::{Alignment, Border, Element, Length, border};

use crate::app::{Message, View};
use crate::ui::theme::Palette;

const HEIGHT: f32 = 36.0;
/// Both tabs share one width, so the orange indicator matches the label's tab and not the free space.
const TAB_WIDTH: f32 = 120.0;

pub fn view<'a>(current: View, maximized: bool, p: &Palette) -> Element<'a, Message> {
    let p = *p;
    let controls = row![
        control(
            include_bytes!("../../assets/window/michi-minimizar-negra.svg"),
            Message::WindowMinimize,
            &p
        ),
        control(maximize_icon(maximized), Message::WindowMaximize, &p),
        control(
            include_bytes!("../../assets/window/michi-cerrar-negra.svg"),
            Message::WindowClose,
            &p
        ),
    ];
    let bar = row![
        tab("Performance", View::Performance, current, &p),
        tab("Processes", View::Processes, current, &p),
        mouse_area(Space::new().width(Length::Fill).height(Length::Fill)).on_press(Message::WindowDrag),
        controls,
    ]
    .align_y(Alignment::Center);
    let strip = container(bar).height(HEIGHT).style(move |_| container::Style {
        background: Some(p.surface.into()),
        ..container::Style::default()
    });
    let line = container(Space::new().height(1.0))
        .width(Length::Fill)
        .style(move |_| container::Style {
            background: Some(p.border.into()),
            ..container::Style::default()
        });
    column![strip, line].into()
}

/// One view of the selector. The active one has the neutral selection and the orange indicator under it.
fn tab<'a>(label: &'a str, view: View, current: View, p: &Palette) -> Element<'a, Message> {
    let p = *p;
    let active = view == current;
    let color = if active { p.accent_text } else { p.text };
    let content = container(text(label).size(14).color(color))
        .padding([0, 16])
        .height(Length::Fill)
        .align_y(Alignment::Center);
    let indicator = container(Space::new().height(2.0))
        .width(Length::Fill)
        .style(move |_| container::Style {
            background: active.then(|| p.accent.into()),
            ..container::Style::default()
        });
    button(column![content, indicator])
        .padding(0)
        .width(TAB_WIDTH)
        .height(Length::Fill)
        .on_press(Message::Show(view))
        .style(move |_, status| flat(&p, status))
        .into()
}

fn control<'a>(icon: &'static [u8], message: Message, p: &Palette) -> Element<'a, Message> {
    let p = *p;
    button(
        container(
            Svg::new(svg::Handle::from_memory(icon))
                .width(16)
                .height(16)
                .style(move |_, _| svg::Style { color: Some(p.text) }),
        )
        .center(HEIGHT),
    )
    .padding(0)
    .on_press(message)
    .style(move |_, status| flat(&p, status))
    .into()
}

fn maximize_icon(maximized: bool) -> &'static [u8] {
    if maximized {
        include_bytes!("../../assets/window/michi-restaurar-negra.svg")
    } else {
        include_bytes!("../../assets/window/michi-maximizar-negra.svg")
    }
}

fn flat(p: &Palette, status: button::Status) -> button::Style {
    button::Style {
        background: (status != button::Status::Active).then(|| p.active.into()),
        text_color: p.text,
        border: Border {
            radius: border::radius(0),
            ..Border::default()
        },
        ..button::Style::default()
    }
}
