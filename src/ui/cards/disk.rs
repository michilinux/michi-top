use iced::widget::{Space, column, progress_bar, row, text};
use iced::{Element, Length, border};

use crate::app::Message;
use crate::model::Model;
use crate::source::disk::DiskRaw;
use crate::ui::cards::{NONE, frame, heading, small};
use crate::ui::format::bytes;
use crate::ui::theme::{Metric, Palette, UI_FONT};

/// Split a list into two columns, the first one longer by one when the count is odd, keeping the order.
pub fn split_columns<T: Clone>(items: &[T]) -> (Vec<T>, Vec<T>) {
    let first = items.len().div_ceil(2);
    (items[..first].to_vec(), items[first..].to_vec())
}

fn entry<'a>(d: &DiskRaw, p: &Palette) -> Element<'a, Message> {
    let pal = *p;
    let used = d.total.saturating_sub(d.free);
    column![
        row![
            text(d.path.clone()).size(13).font(UI_FONT).color(p.text),
            Space::new().width(Length::Fill),
            small(format!("{} free of {}", bytes(d.free), bytes(d.total)), p),
        ]
        .spacing(8),
        progress_bar(0.0..=d.total.max(1) as f32, used as f32)
            .girth(6)
            .style(move |_| progress_bar::Style {
                background: pal.elevated.into(),
                bar: pal.metric(Metric::Disk).into(),
                border: border::rounded(0),
            }),
    ]
    .spacing(4)
    .width(Length::Fill)
    .into()
}

/// Disks: one bar per mount point in two columns, as tall as its rows need.
pub fn view<'a>(m: &'a Model, p: &Palette) -> Element<'a, Message> {
    let body: Element<'a, Message> = if m.disks.is_empty() {
        small(NONE.into(), p).into()
    } else {
        let (left, right) = split_columns(&m.disks);
        let column_of = |disks: Vec<DiskRaw>| {
            disks
                .iter()
                .fold(column![].spacing(10).width(Length::Fill), |c, d| c.push(entry(d, p)))
        };
        row![column_of(left), column_of(right)].spacing(24).into()
    };
    frame(
        column![heading("Disks", Metric::Disk, p), body].spacing(10).into(),
        Length::Shrink,
        Metric::Disk,
        p,
    )
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn disks_split_into_two_columns_without_losing_any() {
        let items: Vec<u32> = (1..=7).collect();
        assert_eq!(split_columns(&items), (vec![1, 2, 3, 4], vec![5, 6, 7]));
        assert_eq!(split_columns::<u32>(&[]), (vec![], vec![]));
        assert_eq!(split_columns(&[9]), (vec![9], vec![]));
        assert_eq!(split_columns(&[1, 2]), (vec![1], vec![2]));
    }
}
