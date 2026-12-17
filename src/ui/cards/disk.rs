use iced::widget::{Space, column, row, text};
use iced::{Element, Length};

use crate::app::Message;
use crate::model::Model;
use crate::source::disk::DiskRaw;
use crate::ui::cards::{NONE, frame, heading, small};
use crate::ui::format::bytes;
use crate::ui::pill;
use crate::ui::theme::{Metric, Palette, UI_FONT, UI_FONT_BOLD};

/// Split a list into two columns, the first one longer by one when the count is odd, keeping the order.
pub fn split_columns<T: Clone>(items: &[T]) -> (Vec<T>, Vec<T>) {
    let first = items.len().div_ceil(2);
    (items[..first].to_vec(), items[first..].to_vec())
}

/// A long mount point is cut to its last part so the free space beside it never wraps: `/run/media/me/DISK` is `…/DISK`.
pub fn short_path(path: &str) -> String {
    if path.chars().count() <= 16 {
        return path.to_string();
    }
    match path.rsplit('/').next().filter(|n| !n.is_empty()) {
        Some(name) => format!("…/{name}"),
        None => path.to_string(),
    }
}

fn entry<'a>(d: &DiskRaw, p: &Palette) -> Element<'a, Message> {
    let free = row![
        text(bytes(d.free)).size(13).font(UI_FONT_BOLD).color(p.text),
        small(format!("free of {}", bytes(d.total)), p).wrapping(text::Wrapping::None),
    ]
    .spacing(6);
    let used = pill::fraction(d.total.saturating_sub(d.free), d.total);
    let usage = row![
        pill::bar(used, p.metric(Metric::Disk), p.bar_rest),
        small(pill::used_percent(d.total, d.free).unwrap_or_else(|| NONE.into()), p),
    ]
    .spacing(8)
    .align_y(iced::Alignment::Center);
    column![
        row![
            text(short_path(&d.path)).size(13).font(UI_FONT).color(p.text),
            Space::new().width(Length::Fill),
            free,
        ]
        .spacing(8),
        usage,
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
    fn long_mount_points_keep_only_their_last_part() {
        assert_eq!(short_path("/"), "/");
        assert_eq!(short_path("/boot/efi"), "/boot/efi");
        assert_eq!(short_path("/run/media/mceron/MCERON"), "…/MCERON");
    }

    #[test]
    fn disks_split_into_two_columns_without_losing_any() {
        let items: Vec<u32> = (1..=7).collect();
        assert_eq!(split_columns(&items), (vec![1, 2, 3, 4], vec![5, 6, 7]));
        assert_eq!(split_columns::<u32>(&[]), (vec![], vec![]));
        assert_eq!(split_columns(&[9]), (vec![9], vec![]));
        assert_eq!(split_columns(&[1, 2]), (vec![1], vec![2]));
    }
}
