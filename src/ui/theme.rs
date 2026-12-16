//! Michi Carbonfox, as `michilinux-docs/themes/README.md` defines it.

use iced::{Color, Font};

/// Ubuntu for the interface.
pub const UI_FONT: Font = Font::with_name("Ubuntu");
/// Hack for technical data; the cards draw their numbers with it.
pub const DATA_FONT: Font = Font::with_name("Hack");

#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Palette {
    pub background: Color,
    pub surface: Color,
    pub elevated: Color,
    /// The active element: hover and pressed.
    pub active: Color,
    pub border: Color,
    pub text: Color,
    pub text_secondary: Color,
    pub accent: Color,
    /// The identity orange as text and icons; darker on the light variant for contrast.
    pub accent_text: Color,
    pub error: Color,
    pub success: Color,
    pub warning: Color,
    pub turquoise: Color,
    /// The neutral selection: a row under the pointer, quieter than the active element.
    pub hover: Color,
    /// The info blue, used to tell a chart apart from the turquoise ones.
    pub info: Color,
}

/// What a graph or bar measures; each has its own colour so two of them are never mistaken for each other.
#[allow(dead_code)] // used by the performance rows in Task 5, which removes this
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Metric {
    Cpu,
    Memory,
    Download,
    Upload,
    Disk,
}

impl Palette {
    #[allow(dead_code)] // as above
    pub fn metric(&self, m: Metric) -> Color {
        match m {
            Metric::Cpu | Metric::Download | Metric::Disk => self.turquoise,
            Metric::Memory => self.info,
            Metric::Upload => self.accent,
        }
    }
}

const fn rgb(hex: u32) -> Color {
    Color::from_rgb8((hex >> 16) as u8, (hex >> 8) as u8, hex as u8)
}

impl Palette {
    pub const fn dark() -> Palette {
        Palette {
            background: rgb(0x161616),
            surface: rgb(0x282828),
            elevated: rgb(0x484848),
            active: rgb(0x525253),
            // the palette defines no dark border; the elevated surface separates without noise
            border: rgb(0x484848),
            text: rgb(0xF2F4F8),
            text_secondary: rgb(0xDFDFE0),
            accent: rgb(0xFF9F43),
            accent_text: rgb(0xFF9F43),
            error: rgb(0xEE5396),
            success: rgb(0x25BE6A),
            warning: rgb(0xE5C07B),
            turquoise: rgb(0x3DDBD9),
            hover: rgb(0x2A2A2A),
            info: rgb(0x78A9FF),
        }
    }

    // ponytail: built and tested, but nothing selects it until the app has a setting or reads the system preference
    #[allow(dead_code)]
    pub const fn light() -> Palette {
        Palette {
            background: rgb(0xF4F4F2),
            surface: rgb(0xFFFFFF),
            elevated: rgb(0xEAEAE8),
            active: rgb(0xD8D8D4),
            border: rgb(0xC9C9C5),
            text: rgb(0x242424),
            text_secondary: rgb(0x626262),
            accent: rgb(0xFF9F43),
            accent_text: rgb(0xA85400),
            error: rgb(0xD93678),
            success: rgb(0x16864A),
            warning: rgb(0xA66A08),
            turquoise: rgb(0x168F8D),
            hover: rgb(0xE5E5E2),
            info: rgb(0x2868B2),
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn dark_matches_carbonfox() {
        let p = Palette::dark();
        assert_eq!(p.background, Color::from_rgb8(0x16, 0x16, 0x16));
        assert_eq!(p.surface, Color::from_rgb8(0x28, 0x28, 0x28));
        assert_eq!(p.accent, Color::from_rgb8(0xFF, 0x9F, 0x43));
    }

    #[test]
    fn light_orange_text_is_darker() {
        let p = Palette::light();
        assert_eq!(p.accent_text, Color::from_rgb8(0xA8, 0x54, 0x00));
        assert_eq!(p.accent, Color::from_rgb8(0xFF, 0x9F, 0x43));
    }

    #[test]
    fn dark_has_the_neutral_selection_and_info_values() {
        let p = Palette::dark();
        assert_eq!(p.hover, Color::from_rgb8(0x2A, 0x2A, 0x2A));
        assert_eq!(p.info, Color::from_rgb8(0x78, 0xA9, 0xFF));
    }

    #[test]
    fn light_has_the_neutral_selection_and_info_values() {
        let p = Palette::light();
        assert_eq!(p.hover, Color::from_rgb8(0xE5, 0xE5, 0xE2));
        assert_eq!(p.info, Color::from_rgb8(0x28, 0x68, 0xB2));
    }

    #[test]
    fn each_metric_has_its_documented_colour() {
        let p = Palette::dark();
        assert_eq!(p.metric(Metric::Cpu), p.turquoise);
        assert_eq!(p.metric(Metric::Memory), p.info);
        assert_eq!(p.metric(Metric::Download), p.turquoise);
        assert_eq!(p.metric(Metric::Upload), p.accent);
        assert_eq!(p.metric(Metric::Disk), p.turquoise);
    }

    #[test]
    fn memory_and_cpu_differ_in_both_palettes() {
        for p in [Palette::dark(), Palette::light()] {
            assert_ne!(p.metric(Metric::Cpu), p.metric(Metric::Memory));
            assert_ne!(p.metric(Metric::Download), p.metric(Metric::Upload));
        }
    }
}
