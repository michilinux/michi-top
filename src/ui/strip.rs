//! How the compact strip of per-thread bars lays out, from a few threads to over a hundred.

/// The narrowest and the widest a bar gets: narrower is unreadable, wider is absurd for a single thread.
pub const MIN_CELL: f32 = 6.0;
pub const MAX_CELL: f32 = 24.0;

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
