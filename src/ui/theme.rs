//! Michi Carbonfox, as `michilinux-docs/themes/README.md` defines it.

use iced::{Color, Font};

/// Ubuntu for the interface.
pub const UI_FONT: Font = Font::with_name("Ubuntu");
/// Hack for technical data; the cards draw their numbers with it.
pub const DATA_FONT: Font = Font::with_name("Hack");
/// Hack in bold, for the main figure of a card.
pub const DATA_FONT_BOLD: Font = Font {
    weight: iced::font::Weight::Bold,
    ..Font::with_name("Hack")
};
/// Ubuntu in medium weight, for card titles.
pub const UI_FONT_MEDIUM: Font = Font {
    weight: iced::font::Weight::Medium,
    ..Font::with_name("Ubuntu")
};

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
    /// Secondary text under figures.
    pub muted: Color,
    /// Table column headers.
    pub header: Color,
    /// The search field.
    pub field: Color,
    /// A block set into a panel, darker than the panel itself.
    pub inset: Color,
    /// A thread bar at rest.
    pub bar_rest: Color,
    pub violet: Color,
    pub emerald: Color,
    pub lime: Color,
    pub cyan: Color,
    /// Text of a destructive action.
    pub danger: Color,
}

/// Radius of cards and panels.
pub const CARD_R: f32 = 10.0;
/// Radius of controls, selected rows and buttons.
pub const CONTROL_R: f32 = 6.0;
/// Radius of the search field.
#[allow(dead_code)] // first used in Task 7, which removes this
pub const FIELD_R: f32 = 8.0;

/// The same colour with another alpha; the alpha is held between 0 and 1 and a NaN counts as 0.
pub fn tint(c: Color, alpha: f32) -> Color {
    let a = if alpha.is_nan() { 0.0 } else { alpha.clamp(0.0, 1.0) };
    Color { a, ..c }
}

/// The thin translucent border of cards and fields: white at 8 %.
pub fn hairline() -> Color {
    tint(Color::WHITE, 0.08)
}

/// What a graph or bar measures; each has its own colour so two of them are never mistaken for each other.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Metric {
    Cpu,
    Memory,
    Download,
    Upload,
    Disk,
}

impl Palette {
    pub fn metric(&self, m: Metric) -> Color {
        match m {
            Metric::Cpu => self.accent,
            Metric::Memory => self.violet,
            Metric::Download => self.emerald,
            Metric::Upload => self.lime,
            Metric::Disk => self.cyan,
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
            muted: rgb(0x9CA3AF),
            header: rgb(0x888888),
            field: rgb(0x202020),
            inset: rgb(0x1E1E1E),
            bar_rest: rgb(0x3A3A3A),
            violet: rgb(0xA855F7),
            emerald: rgb(0x10B981),
            lime: rgb(0x84CC16),
            cyan: rgb(0x06B6D4),
            danger: rgb(0xF87171),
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
            muted: rgb(0x6B7280),
            header: rgb(0x6B6B6B),
            field: rgb(0xFFFFFF),
            inset: rgb(0xF0F0EE),
            bar_rest: rgb(0xE0E0DC),
            violet: rgb(0x7E22CE),
            emerald: rgb(0x047857),
            lime: rgb(0x4D7C0F),
            cyan: rgb(0x0E7490),
            danger: rgb(0xB91C1C),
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

    fn lum(c: Color) -> f32 {
        c.r + c.g + c.b
    }

    #[test]
    fn dark_has_the_brief_colours() {
        let p = Palette::dark();
        assert_eq!(p.muted, Color::from_rgb8(0x9C, 0xA3, 0xAF));
        assert_eq!(p.header, Color::from_rgb8(0x88, 0x88, 0x88));
        assert_eq!(p.field, Color::from_rgb8(0x20, 0x20, 0x20));
        assert_eq!(p.inset, Color::from_rgb8(0x1E, 0x1E, 0x1E));
        assert_eq!(p.bar_rest, Color::from_rgb8(0x3A, 0x3A, 0x3A));
        assert_eq!(p.violet, Color::from_rgb8(0xA8, 0x55, 0xF7));
        assert_eq!(p.emerald, Color::from_rgb8(0x10, 0xB9, 0x81));
        assert_eq!(p.lime, Color::from_rgb8(0x84, 0xCC, 0x16));
        assert_eq!(p.cyan, Color::from_rgb8(0x06, 0xB6, 0xD4));
        assert_eq!(p.danger, Color::from_rgb8(0xF8, 0x71, 0x71));
    }

    #[test]
    fn light_chart_colours_are_darker_than_dark() {
        let (d, l) = (Palette::dark(), Palette::light());
        for (dark, light) in [
            (d.violet, l.violet),
            (d.emerald, l.emerald),
            (d.lime, l.lime),
            (d.cyan, l.cyan),
        ] {
            assert!(lum(light) < lum(dark));
        }
    }

    #[test]
    fn tint_keeps_the_colour_and_sets_the_alpha() {
        let c = tint(Color::from_rgb8(0xFF, 0x9F, 0x43), 0.14);
        let base = Color::from_rgb8(0xFF, 0x9F, 0x43);
        assert_eq!((c.r, c.g, c.b), (base.r, base.g, base.b));
        assert_eq!(c.a, 0.14);
    }

    #[test]
    fn tint_clamps_and_ignores_nan() {
        assert_eq!(tint(Color::WHITE, 3.0).a, 1.0);
        assert_eq!(tint(Color::WHITE, -1.0).a, 0.0);
        assert_eq!(tint(Color::WHITE, f32::NAN).a, 0.0);
    }

    #[test]
    fn hairline_is_white_at_eight_percent() {
        let h = hairline();
        assert_eq!((h.r, h.g, h.b, h.a), (1.0, 1.0, 1.0, 0.08));
    }

    #[test]
    fn each_metric_has_its_new_colour() {
        let p = Palette::dark();
        assert_eq!(p.metric(Metric::Cpu), p.accent);
        assert_eq!(p.metric(Metric::Memory), p.violet);
        assert_eq!(p.metric(Metric::Download), p.emerald);
        assert_eq!(p.metric(Metric::Upload), p.lime);
        assert_eq!(p.metric(Metric::Disk), p.cyan);
    }

    #[test]
    fn all_metric_colours_differ() {
        for p in [Palette::dark(), Palette::light()] {
            let all = [
                Metric::Cpu,
                Metric::Memory,
                Metric::Download,
                Metric::Upload,
                Metric::Disk,
            ]
            .map(|m| p.metric(m));
            for i in 0..all.len() {
                for j in i + 1..all.len() {
                    assert_ne!(all[i], all[j]);
                }
            }
        }
    }
}
