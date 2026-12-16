//! The process table: only the rows in view are built, however many processes there are.

use std::ops::Range;

use iced::alignment::Horizontal;
use iced::widget::text::Wrapping;
use iced::widget::{Space, button, column, container, row, scrollable, text};
use iced::{Border, Element, Length, Padding, border};

use crate::app::Message;
use crate::ui::format::bytes;
use crate::ui::processes::{Col, Msg, ProcView, State};
use crate::ui::theme::{DATA_FONT, Palette, UI_FONT};

pub const ROW_H: f32 = 26.0;
/// Rows built above and below the viewport so a fast scroll never shows a blank.
pub const OVERSCAN: usize = 3;

const PID_W: f32 = 72.0;
const CPU_W: f32 = 72.0;
const MEM_W: f32 = 90.0;
/// Space to the right of a numeric column, so right-aligned figures do not touch the next column.
const GAP: f32 = 12.0;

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

/// CPU as the row shows it; anything that is not a usable number counts as 0.
pub fn cpu_text(cpu: f32) -> String {
    let cpu = if cpu.is_finite() && cpu > 0.0 { cpu } else { 0.0 };
    format!("{cpu:.1}%")
}

pub fn mem_text(mem: u64) -> String {
    bytes(mem)
}

/// The name: interface font, on one line, clipped when it does not fit so it never pushes the numbers aside.
fn name_cell<'a>(value: String, color: iced::Color) -> Element<'a, Message> {
    container(text(value).size(13).font(UI_FONT).color(color).wrapping(Wrapping::None))
        .width(Length::Fill)
        .clip(true)
        .into()
}

/// A number: data font, aligned to the right of its fixed width, with a gap before the next column.
fn number_cell<'a>(value: String, width: f32, color: iced::Color) -> Element<'a, Message> {
    container(text(value).size(13).font(DATA_FONT).color(color))
        .width(Length::Fixed(width))
        .align_x(Horizontal::Right)
        .padding(Padding {
            right: GAP,
            ..Padding::ZERO
        })
        .into()
}

fn header<'a>(state: &State, p: &Palette) -> Element<'a, Message> {
    let p = *p;
    let head = |label: &'static str, col: Col, width: Length, align: Horizontal| {
        let arrow = match (state.col == col, state.descending) {
            (false, _) => "",
            (true, true) => " ▼",
            (true, false) => " ▲",
        };
        let color = if state.col == col { p.accent } else { p.text_secondary };
        button(
            text(format!("{label}{arrow}"))
                .size(12)
                .font(UI_FONT)
                .color(color)
                .width(Length::Fill)
                .align_x(align),
        )
        .on_press(Message::Processes(Msg::SortBy(col)))
        .padding(Padding {
            right: if align == Horizontal::Right { GAP } else { 0.0 },
            ..Padding::ZERO
        })
        .width(width)
        .style(|_, _| button::Style::default())
    };
    let labels = row![
        head("Name", Col::Name, Length::Fill, Horizontal::Left),
        head("PID", Col::Pid, Length::Fixed(PID_W), Horizontal::Right),
        head("CPU", Col::Cpu, Length::Fixed(CPU_W), Horizontal::Right),
        head("Memory", Col::Memory, Length::Fixed(MEM_W), Horizontal::Right),
    ]
    .padding(Padding {
        top: 6.0,
        bottom: 6.0,
        left: 12.0,
        right: 12.0,
    });
    // a 1 px line under the header separates it from the rows
    let line = container(Space::new())
        .width(Length::Fill)
        .height(Length::Fixed(1.0))
        .style(move |_| container::Style {
            background: Some(p.border.into()),
            ..container::Style::default()
        });
    column![labels, line].into()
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
        name_cell(r.name.clone(), p.text),
        number_cell(r.pid.to_string(), PID_W, p.text_secondary),
        number_cell(cpu_text(r.cpu), CPU_W, p.text),
        number_cell(mem_text(r.mem), MEM_W, p.text),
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
    fn cell_widths_leave_room_for_the_name() {
        // the smallest window, the panel beside the table and the paddings around both
        let room = 640.0 - crate::ui::processes::panel::WIDTH - 12.0 * 3.0 - 2.0 * 12.0;
        assert!(
            room - (PID_W + CPU_W + MEM_W) > 60.0,
            "the name column would be squeezed out"
        );
    }

    #[test]
    fn numeric_text_is_what_the_row_shows() {
        assert_eq!(cpu_text(6.0), "6.0%");
        assert_eq!(cpu_text(0.0), "0.0%");
        assert_eq!(cpu_text(f32::NAN), "0.0%");
        assert_eq!(cpu_text(-3.0), "0.0%");
        assert_eq!(mem_text(248 * 1024 * 1024), crate::ui::format::bytes(248 * 1024 * 1024));
    }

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
