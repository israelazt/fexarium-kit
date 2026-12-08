//! The ten text styles of the design system.

use fx_draw::{Family, Font, Weight};

pub use crate::generated::{ACTION, BODY, BRAND, CODE, DATA, DISPLAY, ROW, TERMINAL, TITLE, TOAST};

/// A style of the type scale, in logical pixels.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct TextStyle {
    /// The family.
    pub family: Family,
    /// The size at 100 % scaling.
    pub size_px: u16,
    /// The weight.
    pub weight: Weight,
    /// Line height in percent of the size.
    pub line_height_pct: u16,
    /// Letter spacing in thousandths of the size.
    pub tracking_milli_em: i16,
    /// Written in capitals.
    pub upper: bool,
    /// Figures as wide as the widest one.
    pub tabular: bool,
}

impl TextStyle {
    /// The font at a screen scale.
    pub fn font(self, scale: f32) -> Font {
        let size = (f32::from(self.size_px) * scale).round().max(1.0);
        Font {
            family: self.family,
            size_px: size as u16,
            weight: self.weight,
            tracking: self.tracking_milli_em,
            tabular: self.tabular,
        }
    }

    /// The distance between baselines at a screen scale.
    pub fn line_height(self, scale: f32) -> i32 {
        let logical = f32::from(self.size_px) * f32::from(self.line_height_pct) / 100.0;
        (logical * scale).round() as i32
    }

    /// The same style with tabular figures, for values that change.
    pub const fn tabular(self) -> Self {
        Self {
            tabular: true,
            ..self
        }
    }

    /// The same style at another size and weight, for the few places a guide asks for it.
    pub const fn sized(self, size_px: u16, weight: Weight) -> Self {
        Self {
            size_px,
            weight,
            ..self
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    const JSON: &str = include_str!("../../../design/system/tokens.json");

    const ALL: [(&str, TextStyle); 10] = [
        ("display", DISPLAY),
        ("action", ACTION),
        ("title", TITLE),
        ("toast", TOAST),
        ("brand", BRAND),
        ("row", ROW),
        ("body", BODY),
        ("data", DATA),
        ("code", CODE),
        ("terminal", TERMINAL),
    ];

    #[test]
    fn every_style_is_the_one_in_the_tokens_file() {
        let json: String = JSON.chars().filter(|c| !c.is_whitespace()).collect();
        for (name, style) in ALL {
            let from = json.find(&format!("\"name\":\"{name}\",\"fontSize\""));
            let entry = &json[from.unwrap_or_else(|| panic!("{name} not found"))..];
            let entry = &entry[..entry.find('}').unwrap_or(entry.len())];
            let size = format!("\"fontSize\":\"{}px\"", style.size_px);
            let weight = format!("\"fontWeight\":{}", style.weight.value());
            assert!(entry.contains(&size), "{name}: {size}");
            assert!(entry.contains(&weight), "{name}: {weight}");
        }
    }

    #[test]
    fn no_style_is_below_16_px() {
        assert!(ALL.iter().all(|(_, s)| s.size_px >= 16));
    }

    #[test]
    fn titles_are_in_capitals_and_running_text_is_not() {
        let upper: Vec<&str> = ALL.iter().filter(|s| s.1.upper).map(|s| s.0).collect();
        assert_eq!(upper, ["display", "action", "title", "brand"]);
    }

    #[test]
    fn a_style_scales_with_the_screen() {
        assert_eq!(BODY.font(1.5).size_px, 30);
        assert_eq!(BODY.line_height(1.0), 26);
    }
}
