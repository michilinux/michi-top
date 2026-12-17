use iced::widget::{canvas, column, row, text};
use iced::{Element, Length};

use crate::app::Message;
use crate::model::Model;
use crate::ui::cards::{NONE, big, metric_row};
use crate::ui::format::rate;
use crate::ui::graph::{self, Graph, Line, guides, scale_max};
use crate::ui::theme::{Metric, Palette, UI_FONT_BOLD};

/// The scale never drops below 10 KiB/s, so a trickle of bytes does not look like a surge.
const FLOOR: f32 = 10.0 * 1024.0;

pub fn view<'a>(m: &'a Model, p: &Palette) -> Element<'a, Message> {
    let Some(now) = m.net_now else {
        return metric_row(
            "Network",
            Metric::Download,
            big(NONE.into(), p).into(),
            iced::widget::Space::new().into(),
            p,
        );
    };
    let down = graph::series(&m.net, |n| n.down as f32);
    let up = graph::series(&m.net, |n| n.up as f32);
    let peaks: Vec<f32> = down.iter().chain(&up).map(|&(_, v)| v).collect();
    let max = scale_max(&peaks, FLOOR);
    let labels = guides(max).map(|v| rate(v as f64));
    // the arrows tell download from upload as well as the colours do
    let line = |arrow: &'static str, metric: Metric, value: f64| {
        row![
            text(arrow).size(14).color(p.metric(metric)),
            text(rate(value)).size(20).font(UI_FONT_BOLD).color(p.text)
        ]
        .spacing(8)
        .align_y(iced::Alignment::Center)
    };
    let figures = column![line("▼", Metric::Download, now.down), line("▲", Metric::Upload, now.up)].spacing(4);
    let graph = canvas(Graph {
        lines: vec![
            Line {
                series: down,
                color: p.metric(Metric::Download),
                fill: true,
            },
            Line {
                series: up,
                color: p.metric(Metric::Upload),
                fill: false,
            },
        ],
        max,
        labels,
        text: p.text_secondary,
        guide: crate::ui::theme::tint(p.text, 0.12),
    })
    .width(Length::Fill)
    .height(Length::Fill);
    metric_row("Network", Metric::Download, figures.into(), graph.into(), p)
}
