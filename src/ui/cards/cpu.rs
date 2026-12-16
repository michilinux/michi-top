use iced::widget::{canvas, column};
use iced::{Element, Length};

use crate::app::Message;
use crate::model::Model;
use crate::ui::cards::{NONE, big, metric_row, small};
use crate::ui::graph::{self, Graph, Line};
use crate::ui::strip::Strip;
use crate::ui::theme::{Metric, Palette};

/// The total CPU use for the big figure; a dash when there is no value yet or it is not a number.
pub fn cpu_figure(now: Option<f32>) -> String {
    match now {
        Some(v) if v.is_finite() => format!("{v:.0}%"),
        _ => NONE.into(),
    }
}

pub fn view<'a>(m: &'a Model, p: &Palette) -> Element<'a, Message> {
    let now = m.cpu.iter().last().map(|(_, v)| *v);
    // temperature and load average share one line: three short facts that fit beside nothing else
    let mut facts = Vec::new();
    if let Some(t) = m.temp {
        facts.push(format!("{t:.0}°C"));
    }
    if let Some([a, b, c]) = m.load {
        facts.push(format!("Load {a:.2} {b:.2} {c:.2}"));
    }
    let strip = canvas(Strip {
        threads: m.threads.clone(),
        bar: p.metric(Metric::Cpu),
        track: p.elevated,
    })
    .width(Length::Fill)
    .height(Length::Fixed(40.0));
    let mut figures = column![big(cpu_figure(now), p)].spacing(6);
    if !facts.is_empty() {
        figures = figures.push(small(facts.join("  ·  "), p));
    }
    let figures = figures.push(strip);
    let graph = canvas(Graph {
        lines: vec![Line {
            series: graph::series(&m.cpu, |v| *v),
            color: p.metric(Metric::Cpu),
            fill: true,
        }],
        max: 100.0,
        labels: ["0%".into(), "50%".into(), "100%".into()],
        text: p.text_secondary,
        guide: crate::ui::theme::tint(p.text, 0.12),
    })
    .width(Length::Fill)
    .height(Length::Fill);
    metric_row("CPU", Metric::Cpu, figures.into(), graph.into(), p)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn figures_show_a_dash_when_a_source_is_missing() {
        assert_eq!(cpu_figure(None), "–");
        assert_eq!(cpu_figure(Some(0.2316)), "0%");
        assert_eq!(cpu_figure(Some(f32::NAN)), "–");
        assert_eq!(cpu_figure(Some(73.6)), "74%");
    }
}
