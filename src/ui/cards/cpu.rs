use iced::widget::{Space, canvas, column, row, text};
use iced::{Color, Element, Length};

use crate::app::Message;
use crate::model::Model;
use crate::ui::cards::{NONE, big, metric_row, small};
use crate::ui::graph::{self, Graph, Line};
use crate::ui::icons::{Icon, icon};
use crate::ui::strip::Strip;
use crate::ui::theme::{DATA_FONT, Metric, Palette};

/// The accent lightened towards white, for the big CPU figure.
fn light_accent(p: &Palette) -> Color {
    let a = p.accent;
    Color::from_rgb(
        a.r + (1.0 - a.r) * 0.45,
        a.g + (1.0 - a.g) * 0.45,
        a.b + (1.0 - a.b) * 0.45,
    )
}

/// The total CPU use for the big figure; a dash when there is no value yet or it is not a number.
pub fn cpu_figure(now: Option<f32>) -> String {
    match now {
        Some(v) if v.is_finite() => format!("{v:.0}%"),
        _ => NONE.into(),
    }
}

pub fn view<'a>(m: &'a Model, p: &Palette) -> Element<'a, Message> {
    let now = m.cpu.iter().last().map(|(_, v)| *v);
    // temperature and load average share one line, each with its small icon
    let mut facts = row![].spacing(6).align_y(iced::Alignment::Center);
    if let Some(t) = m.temp {
        facts = facts
            .push(icon(Icon::Thermometer, 16.0, p.muted))
            .push(text(format!("{t:.0}°C")).size(13).font(DATA_FONT).color(p.text));
    }
    if let Some([a, b, c]) = m.load {
        facts = facts
            .push(Space::new().width(Length::Fixed(6.0)))
            .push(icon(Icon::Load, 16.0, p.muted))
            .push(small("Load".into(), p))
            .push(
                text(format!("{a:.2}  {b:.2}  {c:.2}"))
                    .size(13)
                    .font(DATA_FONT)
                    .color(p.text),
            );
    }
    let strip = canvas(Strip {
        threads: m.threads.clone(),
        bar: p.metric(Metric::Cpu),
        track: p.bar_rest,
    })
    .width(Length::Fill)
    .height(Length::Fixed(40.0));
    let figures = column![big(cpu_figure(now), p).color(light_accent(p)), facts, strip].spacing(6);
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
