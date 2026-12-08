//! How a text is set: family, weight, size and placement.

use crate::Rgba;

/// The weight of the letters.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Default)]
pub enum Weight {
    /// 400, for the monospaced family.
    Regular,
    /// 500.
    Medium,
    /// 600.
    #[default]
    SemiBold,
    /// 700.
    Bold,
    /// 800.
    ExtraBold,
}

impl Weight {
    /// The numeric weight, as fonts name it.
    pub const fn value(self) -> u16 {
        match self {
            Self::Regular => 400,
            Self::Medium => 500,
            Self::SemiBold => 600,
            Self::Bold => 700,
            Self::ExtraBold => 800,
        }
    }
}

/// Which family of letters.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Default)]
pub enum Family {
    /// The words of the interface.
    #[default]
    Ui,
    /// Paths, hashes and terminals.
    Mono,
}

/// How a text is set, in physical pixels.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Default)]
pub struct Font {
    /// The family.
    pub family: Family,
    /// The size of the letters.
    pub size_px: u16,
    /// The weight.
    pub weight: Weight,
    /// Extra space after each letter, in thousandths of the size.
    pub tracking: i16,
    /// All figures as wide as the widest one, so changing numbers do not move.
    pub tabular: bool,
}

impl Font {
    /// A font of the interface's family.
    pub const fn ui(size_px: u16, weight: Weight) -> Self {
        Self {
            family: Family::Ui,
            size_px,
            weight,
            tracking: 0,
            tabular: false,
        }
    }

    /// The same font with tabular figures.
    pub const fn tabular(self) -> Self {
        Self {
            tabular: true,
            ..self
        }
    }
}

/// Where a text sits horizontally in its area.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Default)]
pub enum Align {
    /// Against the left edge.
    #[default]
    Start,
    /// In the middle.
    Center,
    /// Against the right edge.
    End,
}

/// Where a text sits vertically. See "Writing your own painter" in `ARCHITECTURE.md`.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Default)]
pub enum VAlign {
    /// The baseline of the first line is at `area.y + ascent`.
    Top,
    /// The capitals are centred in the area (not the font's box).
    #[default]
    Center,
}

/// How many lines a text may take.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Default)]
pub enum Lines {
    /// One line; what does not fit is cut and ends in "…".
    #[default]
    One,
    /// Wraps at the width of the area; the last line allowed ends in "…" if there is more.
    Wrap {
        /// From one baseline to the next.
        line_height_px: u16,
        /// The most lines.
        max: u8,
    },
}

/// How a piece of text is painted.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct TextRun {
    /// The letters.
    pub font: Font,
    /// Their colour.
    pub color: Rgba,
    /// Horizontal placement.
    pub align: Align,
    /// Vertical placement.
    pub valign: VAlign,
    /// One line or several.
    pub lines: Lines,
    /// How many degrees the letters lean to the right, around the middle of the capitals. Only
    /// the brand uses it.
    pub slant_deg: u8,
}

impl TextRun {
    /// One line, against the left edge, capitals centred.
    pub const fn new(font: Font, color: Rgba) -> Self {
        Self {
            font,
            color,
            align: Align::Start,
            valign: VAlign::Center,
            lines: Lines::One,
            slant_deg: 0,
        }
    }

    /// Leaning `degrees` to the right.
    pub const fn slanted(self, degrees: u8) -> Self {
        Self {
            slant_deg: degrees,
            ..self
        }
    }

    /// Centred horizontally.
    pub const fn center(self) -> Self {
        Self {
            align: Align::Center,
            ..self
        }
    }

    /// Against the right edge.
    pub const fn end(self) -> Self {
        Self {
            align: Align::End,
            ..self
        }
    }

    /// Placed by its baseline from the top of the area.
    pub const fn top(self) -> Self {
        Self {
            valign: VAlign::Top,
            ..self
        }
    }

    /// Wrapped in up to `max` lines.
    pub const fn wrap(self, line_height_px: u16, max: u8) -> Self {
        Self {
            lines: Lines::Wrap {
                line_height_px,
                max,
            },
            ..self
        }
    }
}
