use iced::widget::{column, progress_bar, row, scrollable, text};
use iced::{Element, Length, border};

use crate::app::Message;
use crate::model::Model;
use crate::ui::cards::{NONE, big, card, small};
use crate::ui::format::bytes;
use crate::ui::theme::Palette;

pub fn view<'a>(m: &'a Model, p: &Palette) -> Element<'a, Message> {
    if m.disks.is_empty() {
        return card("Disks", big(NONE.into(), p).into(), p);
    }
    let pal = *p;
    let mut list = column![].spacing(10).padding(iced::Padding {
        right: 12.0,
        ..iced::Padding::ZERO
    });
    for d in &m.disks {
        let used = d.total.saturating_sub(d.free);
        list = list.push(
            column![
                row![
                    text(d.path.as_str()).size(13).color(p.text),
                    iced::widget::Space::new().width(Length::Fill),
                    small(format!("{} free of {}", bytes(d.free), bytes(d.total)), p),
                ],
                progress_bar(0.0..=d.total.max(1) as f32, used as f32)
                    .girth(6)
                    .style(move |_| progress_bar::Style {
                        background: pal.elevated.into(),
                        bar: pal.turquoise.into(),
                        border: border::rounded(0),
                    }),
            ]
            .spacing(4),
        );
    }
    card("Disks", scrollable(list).height(Length::Fill).into(), p)
}
