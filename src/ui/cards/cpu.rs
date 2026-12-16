use iced::widget::{canvas, column, row};
use iced::{Element, Length};

use crate::app::Message;
use crate::model::Model;
use crate::ui::cards::{NONE, big, card, small};
use crate::ui::graph::{self, Graph, Line};
use crate::ui::strip::Strip;
use crate::ui::theme::Palette;

pub fn view<'a>(m: &'a Model, p: &Palette) -> Element<'a, Message> {
    let now = m
        .cpu
        .iter()
        .last()
        .map(|(_, v)| format!("{v:.0}%"))
        .unwrap_or(NONE.into());
    let mut head = row![big(now, p)].spacing(12).align_y(iced::Alignment::Center);
    if let Some(t) = m.temp {
        head = head.push(small(format!("{t:.0}°C"), p));
    }
    let graph = canvas(Graph {
        lines: vec![Line {
            series: graph::series(&m.cpu, |v| *v),
            color: p.turquoise,
            fill: true,
        }],
        max: 100.0,
        labels: ["0%".into(), "50%".into(), "100%".into()],
        text: p.text_secondary,
        guide: p.elevated,
    })
    .width(Length::Fill)
    .height(Length::Fill);
    let strip = canvas(Strip {
        threads: m.threads.clone(),
        bar: p.turquoise,
        track: p.elevated,
    })
    .width(Length::Fill)
    .height(Length::Fixed(56.0));
    let mut body = column![head, graph, strip].spacing(8);
    if let Some([a, b, c]) = m.load {
        body = body.push(small(format!("Load {a:.2}  {b:.2}  {c:.2}"), p));
    }
    card("CPU", body.into(), p)
}
