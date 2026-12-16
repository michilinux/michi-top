use iced::widget::{canvas, column, row};
use iced::{Element, Length};

use crate::app::Message;
use crate::model::Model;
use crate::ui::cards::{NONE, big, card};
use crate::ui::format::rate;
use crate::ui::graph::{self, Graph, Line, guides, scale_max};
use crate::ui::theme::Palette;

/// The scale never drops below 10 KiB/s, so a trickle of bytes does not look like a surge.
const FLOOR: f32 = 10.0 * 1024.0;

pub fn view<'a>(m: &'a Model, p: &Palette) -> Element<'a, Message> {
    let Some(now) = m.net_now else {
        return card("Network", big(NONE.into(), p).into(), p);
    };
    let down = graph::series(&m.net, |n| n.down as f32);
    let up = graph::series(&m.net, |n| n.up as f32);
    let peaks: Vec<f32> = down.iter().chain(&up).map(|&(_, v)| v).collect();
    let max = scale_max(&peaks, FLOOR);
    let labels = guides(max).map(|v| rate(v as f64));
    let graph = canvas(Graph {
        lines: vec![
            Line {
                series: down,
                color: p.turquoise,
                fill: true,
            },
            Line {
                series: up,
                color: p.accent,
                fill: false,
            },
        ],
        max,
        labels,
        text: p.text_secondary,
        guide: p.elevated,
    })
    .width(Length::Fill)
    .height(Length::Fill);
    let head = row![
        big(format!("▼ {}", rate(now.down)), p),
        big(format!("▲ {}", rate(now.up)), p)
    ]
    .spacing(24);
    card("Network", column![head, graph].spacing(8).into(), p)
}
