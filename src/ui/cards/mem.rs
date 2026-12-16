use iced::widget::{canvas, column, row};
use iced::{Element, Length};

use crate::app::Message;
use crate::model::Model;
use crate::ui::cards::{NONE, big, metric_row, small};
use crate::ui::format::kib;
use crate::ui::graph::{self, Graph, Line, guides};
use crate::ui::pill;
use crate::ui::theme::{Metric, Palette};

pub fn view<'a>(m: &'a Model, p: &Palette) -> Element<'a, Message> {
    let Some(mem) = m.mem else {
        return metric_row(
            "Memory",
            Metric::Memory,
            big(NONE.into(), p).into(),
            iced::widget::Space::new().into(),
            p,
        );
    };
    let mut amounts = row![small(format!("Cache {}", kib(mem.cached_kib)), p)].spacing(10);
    // a machine without swap has no swap part, not "0 B / 0 B"
    if mem.swap_total_kib > 0 {
        amounts = amounts.push(small("·".into(), p)).push(small(
            format!("Swap {} / {}", kib(mem.swap_used_kib), kib(mem.swap_total_kib)),
            p,
        ));
    }
    let mut figures = column![
        row![
            big(kib(mem.used_kib), p),
            small(format!("of {}", kib(mem.total_kib)), p)
        ]
        .spacing(8)
        .align_y(iced::Alignment::End),
        amounts,
    ]
    .spacing(6);
    // the pill and the share of memory in use; the amounts above stay
    let share = pill::fraction(mem.used_kib, mem.total_kib);
    let usage = row![
        pill::bar(share, p.metric(Metric::Memory), p.bar_rest),
        small(
            pill::percent(mem.used_kib, mem.total_kib).unwrap_or_else(|| NONE.into()),
            p
        ),
    ]
    .spacing(8)
    .width(Length::Fill)
    .align_y(iced::Alignment::Center);
    figures = figures.push(usage);
    let labels = guides(mem.total_kib as f32).map(|v| kib(v as u64));
    let graph = canvas(Graph {
        lines: vec![Line {
            series: graph::series(&m.mem_used, |v| *v),
            color: p.metric(Metric::Memory),
            fill: true,
        }],
        max: mem.total_kib as f32,
        labels,
        text: p.text_secondary,
        guide: crate::ui::theme::tint(p.text, 0.12),
    })
    .width(Length::Fill)
    .height(Length::Fill);
    metric_row("Memory", Metric::Memory, figures.into(), graph.into(), p)
}
