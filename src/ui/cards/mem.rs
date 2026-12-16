use iced::widget::{canvas, column};
use iced::{Element, Length};

use crate::app::Message;
use crate::model::Model;
use crate::ui::cards::{NONE, big, card, small};
use crate::ui::format::kib;
use crate::ui::graph::{self, Graph, Line, guides};
use crate::ui::theme::Palette;

pub fn view<'a>(m: &'a Model, p: &Palette) -> Element<'a, Message> {
    let Some(mem) = m.mem else {
        return card("Memory", big(NONE.into(), p).into(), p);
    };
    let [bottom, middle, top] = guides(mem.total_kib as f32).map(|v| kib(v as u64));
    let graph = canvas(Graph {
        lines: vec![Line {
            series: graph::series(&m.mem_used, |v| *v),
            color: p.turquoise,
            fill: true,
        }],
        max: mem.total_kib as f32,
        labels: [bottom, middle, top],
        text: p.text_secondary,
        guide: p.elevated,
    })
    .width(Length::Fill)
    .height(Length::Fill);
    let mut body = column![big(format!("{} / {}", kib(mem.used_kib), kib(mem.total_kib)), p), graph].spacing(8);
    body = body.push(small(format!("Cache {}", kib(mem.cached_kib)), p));
    // a machine without swap has no swap line, not "0 B / 0 B"
    if mem.swap_total_kib > 0 {
        body = body.push(small(
            format!("Swap {} / {}", kib(mem.swap_used_kib), kib(mem.swap_total_kib)),
            p,
        ));
    }
    card("Memory", body.into(), p)
}
