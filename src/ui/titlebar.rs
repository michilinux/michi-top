//! The window's own title bar: the view selector on the left, the window controls on the right.

use iced::widget::{Space, Svg, button, column, container, mouse_area, row, svg, text};
use iced::{Alignment, Border, Element, Length, border};

use crate::app::{Message, View};
use crate::ui::icons::{Icon, icon};
use crate::ui::theme::{CONTROL_R, Palette, UI_FONT, tint};

const HEIGHT: f32 = 36.0;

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
    ]
    .spacing(8)
    .align_y(iced::Alignment::Center);
    let tabs = row![
        tab("Performance", Icon::Performance, View::Performance, current, &p),
        tab("Processes", Icon::Processes, View::Processes, current, &p),
    ]
    .spacing(4)
    .padding([0, 8]);
    let bar = row![
        tabs,
        mouse_area(Space::new().width(Length::Fill).height(Length::Fill)).on_press(Message::WindowDrag),
        controls.padding([0, 4]),
    ]
    .spacing(8)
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

/// Background and text colour of a tab: the active one has the orange at 14 % and orange text, the others only text.
pub fn tab_style(active: bool, p: &Palette) -> (Option<iced::Color>, iced::Color) {
    if active {
        (Some(tint(p.accent, 0.14)), p.accent_text)
    } else {
        (None, p.text)
    }
}

/// One view of the selector, a rounded pill with its icon to the left of the label.
fn tab<'a>(label: &'a str, glyph: Icon, view: View, current: View, p: &Palette) -> Element<'a, Message> {
    let p = *p;
    let (background, color) = tab_style(view == current, &p);
    let content = row![
        icon(glyph, 15.0, color),
        text(label).size(14).font(UI_FONT).color(color)
    ]
    .spacing(8)
    .align_y(Alignment::Center);
    button(content)
        .padding([6, 12])
        .on_press(Message::Show(view))
        .style(move |_, status| button::Style {
            background: background
                .or_else(|| (status == button::Status::Hovered).then_some(p.hover))
                .map(Into::into),
            text_color: color,
            border: Border {
                radius: border::radius(CONTROL_R),
                ..Border::default()
            },
            ..button::Style::default()
        })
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
        .center(HEIGHT - 8.0),
    )
    .padding(0)
    .on_press(message)
    .style(move |_, status| round(&p, status))
    .into()
}

fn maximize_icon(maximized: bool) -> &'static [u8] {
    if maximized {
        include_bytes!("../../assets/window/michi-restaurar-negra.svg")
    } else {
        include_bytes!("../../assets/window/michi-maximizar-negra.svg")
    }
}

/// A window control: a round button, a little lighter when hovered.
fn round(p: &Palette, status: button::Status) -> button::Style {
    button::Style {
        background: Some(
            if status == button::Status::Active {
                p.elevated
            } else {
                p.active
            }
            .into(),
        ),
        text_color: p.text,
        border: Border {
            radius: border::radius(HEIGHT / 2.0),
            ..Border::default()
        },
        ..button::Style::default()
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::ui::theme::tint;

    #[test]
    fn active_tab_has_the_orange_tint_and_text() {
        let p = Palette::dark();
        let (background, text) = tab_style(true, &p);
        assert_eq!(background, Some(tint(p.accent, 0.14)));
        assert_eq!(text, p.accent_text);
    }

    #[test]
    fn inactive_tab_has_no_background() {
        let p = Palette::dark();
        let (background, text) = tab_style(false, &p);
        assert_eq!(background, None);
        assert_eq!(text, p.text);
    }
}
