//! The process table: only the rows in view are built, however many processes there are.

use std::ops::Range;

use iced::alignment::Horizontal;
use iced::widget::scrollable::{self, Direction, Scrollbar};
use iced::widget::text::Wrapping;
use iced::widget::{Space, button, column, container, row, text};
use iced::{Border, Element, Length, Padding, border};

use crate::app::Message;
use crate::ui::format::bytes;
use crate::ui::icons::{Icon, icon};
use crate::ui::processes::{Col, Msg, ProcView, State};
use crate::ui::theme::{CONTROL_R, DATA_FONT, Palette, UI_FONT, tint};

/// Height of a row including its 1 px divider.
pub const ROW_H: f32 = 32.0;
/// Space at the left and right of every row, so a selected row floats inside the table.
const ROW_MARGIN: f32 = 8.0;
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

/// Whether a CPU value gets the soft orange pill: only when the text would not read `0.0%`.
pub fn cpu_pill(cpu: f32) -> bool {
    cpu_text(cpu) != "0.0%"
}

/// A column header: 11 px uppercase.
pub fn header_text(label: &str) -> String {
    label.to_uppercase()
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

/// The CPU figure: right-aligned like the other numbers, inside a soft orange pill when it is above 0.0 %.
fn cpu_cell<'a>(cpu: f32, p: &Palette) -> Element<'a, Message> {
    let p = *p;
    let value = container(text(cpu_text(cpu)).size(13).font(DATA_FONT).color(p.text))
        .padding([1, 6])
        .style(move |_| container::Style {
            background: cpu_pill(cpu).then(|| tint(p.accent, 0.14).into()),
            border: border::rounded(CONTROL_R),
            ..container::Style::default()
        });
    container(value)
        .width(Length::Fixed(CPU_W))
        .align_x(Horizontal::Right)
        .padding(Padding {
            right: GAP - 6.0,
            ..Padding::ZERO
        })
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
        let color = if state.col == col { p.accent } else { p.header };
        let mut label_row = row![text(header_text(label)).size(11).font(UI_FONT).color(color)]
            .spacing(4)
            .align_y(iced::Alignment::Center);
        // the sort mark sits after the label of the column the table is sorted by
        if state.col == col {
            let mark = if state.descending {
                Icon::SortDesc
            } else {
                Icon::SortAsc
            };
            label_row = label_row.push(icon(mark, 12.0, color));
        }
        button(container(label_row).width(Length::Fill).align_x(align))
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
        top: 8.0,
        bottom: 8.0,
        left: 12.0 + ROW_MARGIN,
        right: 12.0 + ROW_MARGIN,
    });
    // a 1 px line under the header separates it from the rows
    let line = container(Space::new())
        .width(Length::Fill)
        .height(Length::Fixed(1.0))
        .style(move |_| container::Style {
            background: Some(crate::ui::theme::hairline().into()),
            ..container::Style::default()
        });
    column![labels, line].into()
}

/// The background of a row: the orange tint when selected (even under the pointer), the neutral selection when only
/// hovered, none otherwise.
pub fn row_background(selected: bool, hovered: bool, p: &Palette) -> Option<iced::Color> {
    match (selected, hovered) {
        (true, _) => Some(tint(p.accent, 0.14)),
        (false, true) => Some(p.hover),
        (false, false) => None,
    }
}

/// Width of the orange bar at the left of the selected row.
pub const SELECTION_BAR: f32 = 3.0;

fn line<'a>(r: &ProcView, selected: bool, p: &Palette) -> Element<'a, Message> {
    let pal = *p;
    let columns = row![
        name_cell(r.name.clone(), p.text),
        number_cell(r.pid.to_string(), PID_W, p.text_secondary),
        cpu_cell(r.cpu, p),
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
    let item = button(content)
        .on_press(Message::Processes(Msg::Select(r.key)))
        .height(Length::Fixed(ROW_H - 1.0))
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
                    radius: border::radius(CONTROL_R),
                    ..Border::default()
                },
                ..button::Style::default()
            }
        });
    // a very faint divider under every row, inset like the rows themselves
    let divider = container(Space::new())
        .width(Length::Fill)
        .height(Length::Fixed(1.0))
        .style(move |_| container::Style {
            background: Some(crate::ui::theme::hairline().into()),
            ..container::Style::default()
        });
    container(column![item, divider])
        .padding(Padding {
            left: ROW_MARGIN,
            right: ROW_MARGIN,
            ..Padding::ZERO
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
    let list = scrollable::Scrollable::with_direction(
        rows,
        Direction::Vertical(Scrollbar::new().width(5).scroller_width(5).margin(2)),
    )
    .height(Length::Fill)
    .style(|theme, status| {
        let mut style = scrollable::default(theme, status);
        // a thin rail with no track and a rounded scroller
        style.vertical_rail.background = None;
        style.vertical_rail.scroller.background = tint(iced::Color::WHITE, 0.22).into();
        style.vertical_rail.scroller.border.radius = border::radius(3);
        style
    })
    .on_scroll(|v| {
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
        let room = 640.0 - crate::ui::processes::panel::WIDTH - 12.0 * 3.0 - 2.0 * 12.0 - 2.0 * ROW_MARGIN;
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
    fn selected_row_uses_the_orange_tint_even_when_hovered() {
        let p = Palette::dark();
        let tinted = crate::ui::theme::tint(p.accent, 0.14);
        assert_eq!(row_background(true, true, &p), Some(tinted));
        assert_eq!(row_background(true, false, &p), Some(tinted));
    }

    #[test]
    fn cpu_pill_follows_the_displayed_value() {
        assert!(!cpu_pill(0.0));
        assert!(!cpu_pill(0.04), "0.04 reads 0.0% and gets no pill");
        assert!(cpu_pill(0.05));
        assert!(cpu_pill(73.0));
        assert!(!cpu_pill(f32::NAN));
        assert!(!cpu_pill(-2.0));
    }

    #[test]
    fn header_text_is_uppercase() {
        assert_eq!(header_text("Memory"), "MEMORY");
        assert_eq!(header_text("PID"), "PID");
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
