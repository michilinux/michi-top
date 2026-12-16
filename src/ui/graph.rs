//! The 60 s history of a value, drawn as a line with a soft fill, three guide lines and their numbers.

use iced::alignment::Vertical;
use iced::widget::canvas::gradient::Linear;
use iced::widget::canvas::{self, Frame, LineDash, Path, Stroke, Text};
use iced::widget::text::Alignment;
use iced::{Color, Pixels, Point, Rectangle, Renderer, Theme, mouse};

use crate::model::WINDOW;
use crate::model::history::History;
use crate::ui::theme::DATA_FONT;

/// Room on the left for the numbers of the guide lines, and the margin above and below so the top and bottom numbers
/// are not cut.
const LABEL_W: f32 = 58.0;
const MARGIN_Y: f32 = 8.0;

/// How opaque the fill under a line is at the line itself; it fades to nothing at the base.
pub const FILL_TOP_ALPHA: f32 = 0.35;
/// Dash and gap of the guide lines, in pixels.
const GUIDE_DASH: [f32; 2] = [3.0, 4.0];

/// The vertical gradient under a line: `color` at `FILL_TOP_ALPHA` at `top`, fully transparent at `bottom`.
pub fn fill_gradient(color: Color, top: f32, bottom: f32) -> Linear {
    Linear::new(Point::new(0.0, top), Point::new(0.0, bottom))
        .add_stop(
            0.0,
            Color {
                a: FILL_TOP_ALPHA,
                ..color
            },
        )
        .add_stop(1.0, Color { a: 0.0, ..color })
}

/// How many points an area under the line needs: it takes at least two, so an empty or one-point series has none.
pub fn area_points(pts: &[(f32, f32)]) -> Option<usize> {
    (pts.len() >= 2).then_some(pts.len())
}

/// (seconds ago, value) for every entry of the history, oldest first. Ages count back from the newest entry, so the
/// graph keeps its true time axis whatever the sampling did.
pub fn series<T>(history: &History<T>, value: impl Fn(&T) -> f32) -> Vec<(f32, f32)> {
    let Some(newest) = history.iter().last().map(|(t, _)| t) else {
        return Vec::new();
    };
    history
        .iter()
        .map(|(t, v)| (newest.saturating_duration_since(t).as_secs_f32(), value(v)))
        .collect()
}

/// 0 for anything that is not a number, else the value held between 0 and 1.
fn unit(x: f32) -> f32 {
    if x.is_finite() { x.clamp(0.0, 1.0) } else { 0.0 }
}

/// Where each (seconds ago, value) lands in a box of `width` by `height`: now at the right edge, `window_secs` ago at
/// the left, 0 at the bottom and `max` at the top. Anything outside is held on the edge, so a point never leaves the box.
pub fn points(series: &[(f32, f32)], window_secs: f32, width: f32, height: f32, max: f32) -> Vec<(f32, f32)> {
    series
        .iter()
        .map(|&(age, value)| {
            let x = width * (1.0 - unit(age / window_secs));
            let y = height * (1.0 - unit(value / max));
            (x, y)
        })
        .collect()
}

/// The top of the scale: the peak of the values, but never below `floor`, so a trickle does not look like a surge.
pub fn scale_max(values: &[f32], floor: f32) -> f32 {
    values.iter().copied().filter(|v| v.is_finite()).fold(floor, f32::max)
}

/// The values of the three guide lines: the bottom, the middle and the top of the scale.
pub fn guides(max: f32) -> [f32; 3] {
    [0.0, max / 2.0, max]
}

/// One series to draw: its points as (seconds ago, value), its colour, and whether it has the soft fill under it.
pub struct Line {
    pub series: Vec<(f32, f32)>,
    pub color: Color,
    pub fill: bool,
}

/// A graph of the last 60 s: the lines, the top of the scale, and the text of the three guide lines (bottom to top).
pub struct Graph {
    pub lines: Vec<Line>,
    pub max: f32,
    pub labels: [String; 3],
    pub text: Color,
    pub guide: Color,
}

impl<Message> canvas::Program<Message> for Graph {
    type State = ();

    fn draw(
        &self,
        _: &(),
        renderer: &Renderer,
        _: &Theme,
        bounds: Rectangle,
        _: mouse::Cursor,
    ) -> Vec<canvas::Geometry> {
        let mut frame = Frame::new(renderer, bounds.size());
        let (plot_w, plot_h) = (
            (bounds.width - LABEL_W).max(0.0),
            (bounds.height - 2.0 * MARGIN_Y).max(0.0),
        );
        let at = |x: f32, y: f32| Point::new(LABEL_W + x, MARGIN_Y + y);

        for (i, label) in self.labels.iter().enumerate() {
            let y = plot_h * (1.0 - i as f32 / 2.0);
            frame.stroke(
                &Path::line(at(0.0, y), at(plot_w, y)),
                Stroke {
                    line_dash: LineDash {
                        segments: &GUIDE_DASH,
                        offset: 0,
                    },
                    ..Stroke::default().with_width(1.0).with_color(self.guide)
                },
            );
            frame.fill_text(Text {
                content: label.clone(),
                position: at(-8.0, y),
                color: self.text,
                size: Pixels(11.0),
                font: DATA_FONT,
                align_x: Alignment::Right,
                align_y: Vertical::Center,
                ..Text::default()
            });
        }

        for line in &self.lines {
            let pts = points(&line.series, WINDOW.as_secs_f32(), plot_w, plot_h, self.max);
            let (Some(first), Some(last)) = (pts.first(), pts.last()) else {
                continue;
            };
            let stroke = Path::new(|b| {
                b.move_to(at(first.0, first.1));
                for p in &pts[1..] {
                    b.line_to(at(p.0, p.1));
                }
            });
            if line.fill && area_points(&pts).is_some() {
                let area = Path::new(|b| {
                    b.move_to(at(first.0, plot_h));
                    for p in &pts {
                        b.line_to(at(p.0, p.1));
                    }
                    b.line_to(at(last.0, plot_h));
                    b.close();
                });
                frame.fill(&area, fill_gradient(line.color, MARGIN_Y, MARGIN_Y + plot_h));
            }
            frame.stroke(&stroke, Stroke::default().with_width(2.0).with_color(line.color));
        }
        vec![frame.into_geometry()]
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::model::history::History;
    use std::time::{Duration, Instant};

    #[test]
    fn the_fill_fades_from_a_fifth_of_the_colour_to_nothing() {
        let g = fill_gradient(Color::from_rgb8(0xA8, 0x55, 0xF7), 10.0, 110.0);
        let (first, last) = (g.stops[0].unwrap(), g.stops[1].unwrap());
        assert_eq!((first.offset, first.color.a), (0.0, FILL_TOP_ALPHA));
        assert_eq!((last.offset, last.color.a), (1.0, 0.0));
        assert_eq!((g.start.y, g.end.y), (10.0, 110.0));
        assert_eq!(
            (first.color.r, first.color.g, first.color.b),
            (last.color.r, last.color.g, last.color.b)
        );
    }

    #[test]
    fn a_single_point_series_draws_no_area() {
        assert_eq!(area_points(&[]), None);
        assert_eq!(area_points(&[(1.0, 2.0)]), None);
        assert_eq!(area_points(&[(1.0, 2.0), (3.0, 4.0)]), Some(2));
    }

    #[test]
    fn graph_points_are_inside_the_box() {
        let series = [
            (60.0, 0.0),
            (30.0, 50.0),
            (0.0, 100.0),
            (10.0, 250.0),
            (5.0, -3.0),
            (90.0, 40.0),
        ];
        let pts = points(&series, 60.0, 200.0, 100.0, 100.0);
        assert_eq!(pts.len(), series.len());
        for (x, y) in &pts {
            assert!(
                (0.0..=200.0).contains(x) && (0.0..=100.0).contains(y),
                "({x}, {y}) is outside the box"
            );
        }
        assert_eq!(pts[0], (0.0, 100.0));
        assert_eq!(pts[1], (100.0, 50.0));
        assert_eq!(pts[2], (200.0, 0.0));
        assert_eq!(points(&[], 60.0, 200.0, 100.0, 100.0), vec![]);
    }

    #[test]
    fn graph_points_survive_a_zero_scale() {
        let pts = points(&[(0.0, 5.0)], 60.0, 200.0, 100.0, 0.0);
        assert!(pts[0].1.is_finite() && (0.0..=100.0).contains(&pts[0].1));
        let none = points(&[(0.0, 5.0)], 0.0, 200.0, 100.0, 100.0);
        assert!(none[0].0.is_finite());
    }

    #[test]
    fn series_ages_are_relative_to_the_newest() {
        let t0 = Instant::now();
        let mut h = History::new(Duration::from_secs(60), 100);
        h.push(t0, 1.0_f32);
        h.push(t0 + Duration::from_secs(10), 2.0);
        h.push(t0 + Duration::from_secs(30), 3.0);
        assert_eq!(series(&h, |v| *v), vec![(30.0, 1.0), (20.0, 2.0), (0.0, 3.0)]);
    }

    #[test]
    fn scale_max_follows_the_peak_but_not_below_the_floor() {
        assert_eq!(scale_max(&[10.0, 40.0], 100.0), 100.0);
        assert_eq!(scale_max(&[10.0, 400.0], 100.0), 400.0);
        assert_eq!(scale_max(&[f32::NAN, 5.0], 10.0), 10.0);
        assert_eq!(scale_max(&[], 10.0), 10.0);
    }

    #[test]
    fn guides_are_zero_half_and_max() {
        assert_eq!(guides(80.0), [0.0, 40.0, 80.0]);
    }
}
