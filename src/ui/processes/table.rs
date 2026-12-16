//! The process table: only the rows in view are built, however many processes there are.

use std::ops::Range;

use iced::widget::{Space, button, column, container, row, scrollable, text};
use iced::{Border, Element, Length, Padding, border};

use crate::app::Message;
use crate::ui::format::bytes;
use crate::ui::processes::{Col, Msg, ProcView, State};
use crate::ui::theme::{DATA_FONT, Palette};

pub const ROW_H: f32 = 26.0;
/// Rows built above and below the viewport so a fast scroll never shows a blank.
pub const OVERSCAN: usize = 3;

const PID_W: f32 = 80.0;
const CPU_W: f32 = 80.0;
const MEM_W: f32 = 110.0;

/// The rows to build for a list of `total` rows of `row_h` each, scrolled `offset` down in a viewport `height` tall.
/// Anything unusable (no rows, a zero or NaN size) builds nothing.
pub fn visible(total: usize, row_h: f32, offset: f32, height: f32) -> Range<usize> {
    if total == 0 || row_h.is_nan() || row_h <= 0.0 || !offset.is_finite() || !height.is_finite() {
        return 0..0;
    }
    let first = (offset.max(0.0) / row_h) as usize;
    let last = ((offset.max(0.0) + height.max(0.0)) / row_h).ceil() as usize;
    let end = (last + OVERSCAN).min(total);
    first.saturating_sub(OVERSCAN).min(end)..end
}

/// The heights of the empty space above and below the built rows, so the scrollbar still covers the whole list.
pub fn spacers(total: usize, row_h: f32, built: &Range<usize>) -> (f32, f32) {
    (built.start as f32 * row_h, (total - built.end) as f32 * row_h)
}

fn cell<'a>(value: String, width: Length, color: iced::Color) -> Element<'a, Message> {
    container(text(value).size(13).font(DATA_FONT).color(color))
        .width(width)
        .into()
}

fn header<'a>(state: &State, p: &Palette) -> Element<'a, Message> {
    let p = *p;
    let head = |label: &'static str, col: Col, width: Length| {
        let arrow = match (state.col == col, state.descending) {
            (false, _) => "",
            (true, true) => " ▼",
            (true, false) => " ▲",
        };
        let color = if state.col == col { p.accent } else { p.text_secondary };
        button(text(format!("{label}{arrow}")).size(12).color(color))
            .on_press(Message::Processes(Msg::SortBy(col)))
            .padding(Padding::ZERO)
            .width(width)
            .style(|_, _| button::Style::default())
    };
    row![
        head("Name", Col::Name, Length::Fill),
        head("PID", Col::Pid, Length::Fixed(PID_W)),
        head("CPU", Col::Cpu, Length::Fixed(CPU_W)),
        head("Memory", Col::Memory, Length::Fixed(MEM_W)),
    ]
    .padding([6, 12])
    .into()
}

/// The background of a row: the active element when selected (even under the pointer), the neutral selection when only
/// hovered, none otherwise.
pub fn row_background(selected: bool, hovered: bool, p: &Palette) -> Option<iced::Color> {
    match (selected, hovered) {
        (true, _) => Some(p.active),
        (false, true) => Some(p.hover),
        (false, false) => None,
    }
}

/// Width of the orange bar at the left of the selected row.
pub const SELECTION_BAR: f32 = 2.0;

fn line<'a>(r: &ProcView, selected: bool, p: &Palette) -> Element<'a, Message> {
    let pal = *p;
    let columns = row![
        cell(r.name.clone(), Length::Fill, p.text),
        cell(r.pid.to_string(), Length::Fixed(PID_W), p.text_secondary),
        cell(format!("{:.1}%", r.cpu), Length::Fixed(CPU_W), p.text),
        cell(bytes(r.mem), Length::Fixed(MEM_W), p.text),
    ]
    .padding(Padding {
        left: 10.0,
        ..Padding::ZERO
    });
    // the bar is always there, transparent when not selected, so the columns never shift
    let bar_color = if selected { pal.accent } else { iced::Color::TRANSPARENT };
    let bar = container(Space::new())
        .width(Length::Fixed(SELECTION_BAR))
        .height(Length::Fill)
        .style(move |_| container::Style {
            background: Some(bar_color.into()),
            ..container::Style::default()
        });
    let content = row![bar, columns].align_y(iced::Alignment::Center);
    button(content)
        .on_press(Message::Processes(Msg::Select(r.key)))
        .height(Length::Fixed(ROW_H))
        .width(Length::Fill)
        .padding(Padding {
            right: 12.0,
            ..Padding::ZERO
        })
        .style(move |_, status| {
            let background = row_background(selected, status == button::Status::Hovered, &pal).map(Into::into);
            button::Style {
                background,
                text_color: pal.text,
                border: Border {
                    radius: border::radius(0),
                    ..Border::default()
                },
                ..button::Style::default()
            }
        })
        .into()
}

/// The header and the rows in view; the rest of the list is two empty spacers of the right height.
pub fn view<'a>(state: &'a State, p: &Palette) -> Element<'a, Message> {
    let total = state.shown.len();
    let built = visible(total, ROW_H, state.offset, state.viewport);
    let (above, below) = spacers(total, ROW_H, &built);
    let mut rows = column![Space::new().height(Length::Fixed(above))];
    for r in &state.shown[built.clone()] {
        rows = rows.push(line(r, state.selected == Some(r.key), p));
    }
    rows = rows.push(Space::new().height(Length::Fixed(below)));
    let list = scrollable(rows).height(Length::Fill).on_scroll(|v| {
        Message::Processes(Msg::Scrolled {
            offset: v.absolute_offset().y,
            height: v.bounds().height,
        })
    });
    column![header(state, p), list].into()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn selected_row_uses_the_active_colour_even_when_hovered() {
        let p = Palette::dark();
        assert_eq!(row_background(true, true, &p), Some(p.active));
        assert_eq!(row_background(true, false, &p), Some(p.active));
    }

    #[test]
    fn hovered_row_uses_the_neutral_selection() {
        let p = Palette::dark();
        assert_eq!(row_background(false, true, &p), Some(p.hover));
    }

    #[test]
    fn plain_row_has_no_background() {
        assert_eq!(row_background(false, false, &Palette::dark()), None);
    }

    #[test]
    fn visible_rows_are_only_the_ones_in_view_plus_a_margin() {
        let r = visible(10_000, 24.0, 2400.0, 240.0);
        assert!(r.start <= 100 && r.end >= 110);
        assert!(
            r.len() <= 10 + 2 * OVERSCAN + 1,
            "built {} rows for a 10-row viewport",
            r.len()
        );
    }

    #[test]
    fn visible_rows_stay_inside_the_list() {
        assert_eq!(visible(0, 24.0, 0.0, 240.0), 0..0);
        assert_eq!(visible(5, 24.0, 0.0, 240.0), 0..5);
        let past = visible(5, 24.0, 99_999.0, 240.0);
        assert!(past.end <= 5 && past.start <= past.end);
        assert_eq!(visible(100, 0.0, 0.0, 240.0), 0..0);
        assert_eq!(visible(100, 24.0, f32::NAN, f32::NAN), 0..0);
    }

    #[test]
    fn spacer_heights_keep_the_scroll_extent_of_the_whole_list() {
        let (total, row_h) = (1000, 24.0);
        let r = visible(total, row_h, 4800.0, 240.0);
        let (above, below) = spacers(total, row_h, &r);
        assert_eq!(above + r.len() as f32 * row_h + below, total as f32 * row_h);
    }
}
