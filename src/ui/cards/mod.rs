//! The five cards of the Performance view.

use iced::widget::{column, container, row, text};
use iced::{Border, Color, Element, Length, border};

use crate::app::Message;
use crate::model::Model;
use crate::ui::icons::{Icon, icon};
use crate::ui::theme::{CARD_R, Metric, Palette, UI_FONT, UI_FONT_BOLD, UI_FONT_MEDIUM, hairline, tint};

mod cpu;
mod disk;
mod mem;
mod net;
mod system;

/// Five full-width rows, top to bottom: system (as tall as its facts need), CPU, memory and network share the free height equally, disks takes what its
/// rows need. A wide row gives the 60 s graph room, and the secondary data sits beside it instead of under it.
pub fn view<'a>(model: &'a Model, p: &Palette) -> Element<'a, Message> {
    let fill = |e: Element<'a, Message>| container(e).height(Length::FillPortion(1));
    column![
        system::view(model, p),
        fill(cpu::view(model, p)),
        fill(mem::view(model, p)),
        fill(net::view(model, p)),
        disk::view(model, p),
    ]
    .spacing(12)
    .padding(12)
    .into()
}

/// The tallest figures column of a row (memory: value, total, cache, swap), with the row's padding and label.
#[cfg(test)]
const ROW_MIN_H: f32 = 136.0;
/// The disks row with up to six mount points in two columns.
#[cfg(test)]
const DISKS_MAX_H: f32 = 160.0;
/// The system card: padding, title and three lines of facts.
#[cfg(test)]
const SYSTEM_H: f32 = 122.0;
/// The smallest window: wide enough for the process table beside its panel, tall enough for the four rows.
pub const MIN_WINDOW: (f32, f32) = (640.0, 802.0);

/// The width of the figures on the left of a row.
pub const FIGURES_W: f32 = 330.0;

/// The icon that stands for a metric.
pub fn icon_of(metric: Metric) -> Icon {
    match metric {
        Metric::Cpu => Icon::Cpu,
        Metric::Memory => Icon::Memory,
        Metric::Download | Metric::Upload => Icon::Network,
        Metric::Disk => Icon::Disk,
    }
}

/// The title of a card: its icon in the metric's colour and its name in light grey.
pub fn heading<'a>(label: &str, metric: Metric, p: &Palette) -> Element<'a, Message> {
    row![
        icon(icon_of(metric), 19.0, p.metric(metric)),
        text(label.to_string()).size(16).font(UI_FONT_MEDIUM).color(p.text)
    ]
    .spacing(8)
    .align_y(iced::Alignment::Center)
    .into()
}

/// `a` moved `t` of the way towards `b`, channel by channel; the alpha is `a`'s.
fn mix(a: Color, b: Color, t: f32) -> Color {
    Color {
        r: a.r + (b.r - a.r) * t,
        g: a.g + (b.g - a.g) * t,
        b: a.b + (b.b - a.b) * t,
        a: a.a,
    }
}

/// Background and border of a card: the surface and the hairline with a faint touch of the metric's colour.
pub fn card_tint(metric: Metric, p: &Palette) -> (Color, Color) {
    let hue = p.metric(metric);
    (
        mix(p.surface, hue, 0.03),
        tint(mix(Color::WHITE, hue, 0.35), hairline().a + 0.04),
    )
}

/// A row: the label and the figures on the left, the graph filling the rest.
pub fn metric_row<'a>(
    label: &str,
    metric: Metric,
    figures: Element<'a, Message>,
    graph: Element<'a, Message>,
    p: &Palette,
) -> Element<'a, Message> {
    let left = column![heading(label, metric, p), figures]
        .spacing(8)
        .width(Length::Fixed(FIGURES_W));
    frame(row![left, graph].spacing(16).into(), Length::Fill, metric, p)
}

/// The rounded surface every row sits on, of the given height, tinted by its metric.
pub fn frame<'a>(content: Element<'a, Message>, height: Length, metric: Metric, p: &Palette) -> Element<'a, Message> {
    let (background, border_color) = card_tint(metric, p);
    container(content)
        .padding(14)
        .width(Length::Fill)
        .height(height)
        .style(move |_| container::Style {
            background: Some(background.into()),
            border: Border {
                color: border_color,
                width: 1.0,
                radius: border::radius(CARD_R),
            },
            ..container::Style::default()
        })
        .into()
}

/// A number worth reading at a glance, in the bold data font.
fn big<'a>(value: String, p: &Palette) -> iced::widget::Text<'a> {
    text(value).size(30).font(UI_FONT_BOLD).color(p.text)
}

/// Secondary data, smaller and dimmer.
fn small<'a>(value: String, p: &Palette) -> iced::widget::Text<'a> {
    text(value).size(13).font(UI_FONT).color(p.muted)
}

/// What a card shows while its source has no value: a dash, never a zero.
const NONE: &str = "–";

#[cfg(test)]
mod tests {
    use super::*;

    fn near(a: f32, b: f32, tolerance: f32) -> bool {
        (a - b).abs() <= tolerance
    }

    #[test]
    fn card_tint_is_faint_and_keeps_the_metric_hue() {
        let p = Palette::dark();
        let (bg, border) = card_tint(Metric::Memory, &p);
        let hue = p.metric(Metric::Memory);
        // a faint tint: each channel moves from the plain surface by less than 12 % towards the metric colour
        for (got, base, target) in [
            (bg.r, p.surface.r, hue.r),
            (bg.g, p.surface.g, hue.g),
            (bg.b, p.surface.b, hue.b),
        ] {
            assert!(near(got, base, 0.12 * (target - base).abs() + 1e-6));
        }
        assert_ne!(bg, p.surface);
        assert_ne!(border, hairline());
        assert!(border.a < 0.3, "the border must stay translucent");
    }

    #[test]
    fn card_tint_differs_per_metric() {
        let p = Palette::dark();
        assert_ne!(card_tint(Metric::Cpu, &p), card_tint(Metric::Memory, &p));
        assert_ne!(card_tint(Metric::Download, &p), card_tint(Metric::Disk, &p));
    }

    #[test]
    fn each_metric_has_its_icon() {
        assert_eq!(icon_of(Metric::Cpu), Icon::Cpu);
        assert_eq!(icon_of(Metric::Memory), Icon::Memory);
        assert_eq!(icon_of(Metric::Download), Icon::Network);
        assert_eq!(icon_of(Metric::Upload), Icon::Network);
        assert_eq!(icon_of(Metric::Disk), Icon::Disk);
    }

    #[test]
    fn the_minimum_window_holds_every_row_without_clipping() {
        // title bar, the padding around the rows, the gaps between them, three rows and the disks row
        let needed = 37.0 + 2.0 * 12.0 + 4.0 * 12.0 + SYSTEM_H + 3.0 * ROW_MIN_H + DISKS_MAX_H;
        assert!(
            MIN_WINDOW.1 >= needed,
            "the minimum height {} is below the {needed} the rows need",
            MIN_WINDOW.1
        );
    }
}
