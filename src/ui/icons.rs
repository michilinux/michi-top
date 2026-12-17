//! The line icons of the app: 24 by 24, 1.5 px stroke, drawn with the colour of the text around them.

use iced::widget::{Svg, svg};
use iced::{Color, Element, Length};

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Icon {
    Cpu,
    Memory,
    Network,
    Disk,
    Thermometer,
    System,
    Load,
    Search,
    Process,
    Performance,
    Processes,
    Close,
    End,
    Kill,
    SortAsc,
    SortDesc,
    StateRunning,
    StateWaiting,
    StateStopped,
    StateZombie,
    StateUnknown,
    Link,
}

/// The SVG text of an icon.
pub fn bytes(i: Icon) -> &'static [u8] {
    match i {
        Icon::Cpu => include_bytes!("../../assets/icons/cpu.svg"),
        Icon::Memory => include_bytes!("../../assets/icons/memory.svg"),
        Icon::Network => include_bytes!("../../assets/icons/network.svg"),
        Icon::Disk => include_bytes!("../../assets/icons/disk.svg"),
        Icon::Thermometer => include_bytes!("../../assets/icons/thermometer.svg"),
        Icon::System => include_bytes!("../../assets/icons/system.svg"),
        Icon::Load => include_bytes!("../../assets/icons/load.svg"),
        Icon::Search => include_bytes!("../../assets/icons/search.svg"),
        Icon::Process => include_bytes!("../../assets/icons/process.svg"),
        Icon::Performance => include_bytes!("../../assets/icons/performance.svg"),
        Icon::Processes => include_bytes!("../../assets/icons/processes.svg"),
        Icon::Close => include_bytes!("../../assets/icons/close.svg"),
        Icon::End => include_bytes!("../../assets/icons/end.svg"),
        Icon::Kill => include_bytes!("../../assets/icons/kill.svg"),
        Icon::SortAsc => include_bytes!("../../assets/icons/sort-asc.svg"),
        Icon::SortDesc => include_bytes!("../../assets/icons/sort-desc.svg"),
        Icon::StateRunning => include_bytes!("../../assets/icons/state-running.svg"),
        Icon::StateWaiting => include_bytes!("../../assets/icons/state-waiting.svg"),
        Icon::StateStopped => include_bytes!("../../assets/icons/state-stopped.svg"),
        Icon::StateZombie => include_bytes!("../../assets/icons/state-zombie.svg"),
        Icon::StateUnknown => include_bytes!("../../assets/icons/state-unknown.svg"),
        Icon::Link => include_bytes!("../../assets/icons/link.svg"),
    }
}

/// An icon of `size` pixels in `color`. An SVG the renderer cannot read draws nothing.
pub fn icon<'a, M: 'a>(i: Icon, size: f32, color: Color) -> Element<'a, M> {
    Svg::new(svg::Handle::from_memory(bytes(i)))
        .width(Length::Fixed(size))
        .height(Length::Fixed(size))
        .style(move |_, _| svg::Style { color: Some(color) })
        .into()
}

#[cfg(test)]
mod tests {
    use super::*;

    const ALL: [Icon; 22] = [
        Icon::Cpu,
        Icon::Memory,
        Icon::Network,
        Icon::Disk,
        Icon::Thermometer,
        Icon::System,
        Icon::Load,
        Icon::Search,
        Icon::Process,
        Icon::Performance,
        Icon::Processes,
        Icon::Close,
        Icon::End,
        Icon::Kill,
        Icon::SortAsc,
        Icon::SortDesc,
        Icon::StateRunning,
        Icon::StateWaiting,
        Icon::StateStopped,
        Icon::StateZombie,
        Icon::StateUnknown,
        Icon::Link,
    ];

    #[test]
    fn every_icon_is_a_valid_line_svg() {
        for i in ALL {
            let text = std::str::from_utf8(bytes(i)).expect("an icon is text");
            assert!(text.trim_start().starts_with("<svg"), "{i:?}");
            for needle in [
                "viewBox=\"0 0 24 24\"",
                "stroke-width=\"1.5\"",
                "fill=\"none\"",
                "stroke=\"currentColor\"",
            ] {
                assert!(text.contains(needle), "{i:?} lacks {needle}");
            }
            assert!(text.trim_end().ends_with("</svg>"), "{i:?}");
            // the handle accepts the bytes; whether they render is up to the svg renderer
            let _ = iced::widget::svg::Handle::from_memory(bytes(i));
        }
    }

    #[test]
    fn icons_are_all_different() {
        for (n, a) in ALL.iter().enumerate() {
            for b in &ALL[n + 1..] {
                assert_ne!(bytes(*a), bytes(*b), "{a:?} and {b:?} are the same drawing");
            }
        }
    }
}
