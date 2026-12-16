//! A pill bar: 6 px tall and fully rounded, with the percentage that goes next to it.

use iced::widget::progress_bar;
use iced::{Color, Element, border};

/// The share of `total` that `used` is, from 0 to 1; no share exists for a total of zero.
pub fn fraction(used: u64, total: u64) -> Option<f32> {
    (total > 0).then(|| (used as f64 / total as f64).clamp(0.0, 1.0) as f32)
}

/// That share as a whole percentage, like `55%`.
pub fn percent(used: u64, total: u64) -> Option<String> {
    fraction(used, total).map(|f| format!("{:.0}%", f * 100.0))
}

/// The used percentage of a disk, from its total and its free space.
pub fn used_percent(total: u64, free: u64) -> Option<String> {
    percent(total.saturating_sub(free), total)
}

/// The pill itself: `fraction` of the track filled with `color`. A missing share draws an empty track.
pub fn bar<'a, M: 'a>(fraction: Option<f32>, color: Color, track: Color) -> Element<'a, M> {
    progress_bar(0.0..=1.0, fraction.unwrap_or(0.0))
        .girth(8)
        .style(move |_| progress_bar::Style {
            background: track.into(),
            bar: color.into(),
            border: border::rounded(4),
        })
        .into()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn fraction_is_none_for_a_total_of_zero() {
        assert_eq!(fraction(0, 0), None);
        assert_eq!(fraction(5, 0), None);
    }

    #[test]
    fn fraction_is_clamped_when_used_exceeds_total() {
        assert_eq!(fraction(150, 100), Some(1.0));
        assert_eq!(fraction(0, 100), Some(0.0));
        assert_eq!(fraction(25, 100), Some(0.25));
    }

    #[test]
    fn percent_text_rounds_to_a_whole_number() {
        assert_eq!(percent(554, 1000).as_deref(), Some("55%"));
        assert_eq!(percent(555, 1000).as_deref(), Some("56%"));
        assert_eq!(percent(1, 0), None);
    }

    #[test]
    fn used_percent_of_a_disk_comes_from_total_and_free() {
        assert_eq!(used_percent(1000, 250).as_deref(), Some("75%"));
        // more free than total counts as nothing used
        assert_eq!(used_percent(1000, 5000).as_deref(), Some("0%"));
        assert_eq!(used_percent(0, 0), None);
    }
}
