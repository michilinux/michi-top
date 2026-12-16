//! How the compact strip of per-thread bars lays out, from a few threads to over a hundred, and the widget that draws it.

use iced::border::Radius;
use iced::widget::canvas::{self, Frame, Path};
use iced::{Color, Point, Rectangle, Renderer, Size, Theme, mouse};

/// The narrowest and the widest a bar gets: narrower is unreadable, wider is absurd for a single thread.
pub const MIN_CELL: f32 = 6.0;
pub const MAX_CELL: f32 = 24.0;
/// Radius of the top corners of a thread bar.
const TOP_RADIUS: f32 = 3.0;

/// `cols` bars per row, `rows` rows, each bar `cell` wide.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Layout {
    pub cols: usize,
    pub rows: usize,
    pub cell: f32,
}

/// As many bars per row as fit at the minimum width, wrapping into more rows when the threads outnumber them. No
/// threads give an empty layout; a width of 0 or NaN gives one column.
pub fn layout(threads: usize, width: f32) -> Layout {
    if threads == 0 {
        return Layout {
            cols: 0,
            rows: 0,
            cell: 0.0,
        };
    }
    let width = width.max(0.0);
    let cols = ((width / MIN_CELL).floor() as usize).clamp(1, threads);
    Layout {
        cols,
        rows: threads.div_ceil(cols),
        cell: (width / cols as f32).min(MAX_CELL),
    }
}

/// One thin vertical bar per hardware thread, filled from the bottom by its use; the bars wrap into rows when there are
/// more threads than fit in one.
pub struct Strip {
    pub threads: Vec<f32>,
    pub bar: Color,
    pub track: Color,
}

impl<Message> canvas::Program<Message> for Strip {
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
        let l = layout(self.threads.len(), bounds.width);
        if l.cols > 0 {
            let gap = 1.0;
            // the rows share the height; a strip too short for all of them draws what fits
            let row_h = ((bounds.height - gap * (l.rows as f32 - 1.0)) / l.rows as f32).max(2.0);
            for (i, pct) in self.threads.iter().enumerate() {
                let (col, row) = (i % l.cols, i / l.cols);
                let x = col as f32 * l.cell;
                let y = row as f32 * (row_h + gap);
                if y + row_h > bounds.height + 0.5 {
                    break;
                }
                let size = Size::new((l.cell - gap).max(1.0), row_h);
                let top_rounded = Radius {
                    top_left: TOP_RADIUS,
                    top_right: TOP_RADIUS,
                    bottom_right: TOP_RADIUS,
                    bottom_left: TOP_RADIUS,
                };
                frame.fill(
                    &Path::rounded_rectangle(Point::new(x, y), size, top_rounded),
                    self.track,
                );
                let fill = row_h * (pct / 100.0).clamp(0.0, 1.0);
                if fill > 0.0 {
                    frame.fill(
                        &Path::rounded_rectangle(
                            Point::new(x, y + row_h - fill),
                            Size::new(size.width, fill),
                            top_rounded,
                        ),
                        self.bar,
                    );
                }
            }
        }
        vec![frame.into_geometry()]
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn strip_layout_for_one_thread_and_for_128() {
        let one = layout(1, 300.0);
        assert!(one.cols * one.rows >= 1 && one.cell > 0.0 && one.cell <= MAX_CELL);
        let many = layout(128, 300.0);
        assert!(many.cols * many.rows >= 128);
        assert!(many.cell >= MIN_CELL - f32::EPSILON && many.cols as f32 * many.cell <= 300.0 + 0.01);
    }

    #[test]
    fn strip_layout_never_divides_by_zero() {
        assert_eq!(
            layout(0, 300.0),
            Layout {
                cols: 0,
                rows: 0,
                cell: 0.0
            }
        );
        let thin = layout(128, 0.0);
        assert!(thin.cols >= 1 && thin.cols * thin.rows >= 128);
        assert!(layout(8, f32::NAN).cols >= 1);
        assert!(layout(128, 10.0).cols * layout(128, 10.0).rows >= 128);
    }
}
