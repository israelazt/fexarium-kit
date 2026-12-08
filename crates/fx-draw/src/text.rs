//! Measuring text, and the rules that place it.

use crate::{Font, Rect};

/// The vertical measures of a font, in pixels.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub struct Metrics {
    /// From the baseline to the top of the font's box.
    pub ascent: i32,
    /// From the baseline to the bottom of the font's box.
    pub descent: i32,
    /// From the baseline to the top of a capital.
    pub cap_height: i32,
}

/// What only the painter knows about text. Components take it as `&dyn Measure`, so each is
/// compiled once.
pub trait Measure {
    /// The width of one line.
    fn width(&self, text: &str, font: Font) -> i32;
    /// The vertical measures of a font.
    fn metrics(&self, font: Font) -> Metrics;
    /// The height of `text` wrapped at `width` with this distance between baselines.
    fn wrapped_height(&self, text: &str, font: Font, width: i32, line_height: i32) -> i32;
}

/// The baseline that centres the capitals of `font` in `area`.
pub fn cap_center_y(area: Rect, font: Font, m: &dyn Measure) -> i32 {
    area.y + (area.h + m.metrics(font).cap_height) / 2
}

/// The height of the block that [`stack`] makes: from the top of the primary capitals to the
/// baseline of the first secondary line.
pub fn stack_height(primary: Font, secondary: Font, gap: i32, m: &dyn Measure) -> i32 {
    m.metrics(primary).cap_height + gap + m.metrics(secondary).cap_height
}

/// The rule for a primary text with a secondary one under it: `gap` goes from the baseline of
/// the primary to the top of the secondary capitals. `top` is where the primary capitals start.
///
/// Returns the two areas to paint with [`VAlign::Top`](crate::VAlign::Top); the caller sets
/// their `x` and `w`.
pub fn stack(top: i32, primary: Font, secondary: Font, gap: i32, m: &dyn Measure) -> (Rect, Rect) {
    let (p, s) = (m.metrics(primary), m.metrics(secondary));
    let first = top + p.cap_height;
    let second = first + gap + s.cap_height;
    (
        Rect::new(0, first - p.ascent, 0, p.ascent + p.descent),
        Rect::new(0, second - s.ascent, 0, s.ascent + s.descent),
    )
}

/// As much of `text` as fits in `width`, ending in `…` if it was cut; nothing if not even that
/// does. For text the app builds itself: painters already cut what does not fit.
pub fn shortened(text: &str, font: Font, width: i32, m: &dyn Measure) -> String {
    if m.width(text, font) <= width {
        return text.into();
    }
    text.char_indices()
        .rev()
        .map(|(end, _)| format!("{}…", text[..end].trim_end()))
        .find(|cut| m.width(cut, font) <= width)
        .unwrap_or_default()
}

/// As much of the end of `text` as fits in `width`.
pub fn tail<'a>(text: &'a str, font: Font, width: i32, m: &dyn Measure) -> &'a str {
    text.char_indices()
        .map(|(at, _)| &text[at..])
        .find(|end| m.width(end, font) <= width)
        .unwrap_or("")
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::testing::FakeMeasure;
    use crate::Weight;

    const F: Font = Font::ui(20, Weight::SemiBold);

    #[test]
    fn a_long_text_is_cut_to_what_fits_with_an_ellipsis() {
        // FakeMeasure gives 10 px per letter at this size.
        let m = FakeMeasure;
        assert_eq!(shortened("corto", F, 50, &m), "corto");
        assert_eq!(shortened("ñandú grande", F, 50, &m), "ñand…");
        assert_eq!(
            shortened("uno dos", F, 50, &m),
            "uno…",
            "no space before it"
        );
        assert_eq!(shortened("largo texto", F, 5, &m), "");
        assert_eq!(tail("C:/a/file.rs", F, 70, &m), "file.rs");
    }

    #[test]
    fn the_secondary_text_starts_its_capitals_a_gap_below_the_primary_baseline() {
        let m = FakeMeasure;
        let primary = Font::ui(48, Weight::ExtraBold);
        let secondary = Font::ui(16, Weight::SemiBold);
        let (a, b) = stack(100, primary, secondary, 6, &m);
        let first_baseline = a.y + m.metrics(primary).ascent;
        let second_baseline = b.y + m.metrics(secondary).ascent;
        let cap = m.metrics(secondary).cap_height;
        assert_eq!(second_baseline - cap - first_baseline, 6);
        assert_eq!(first_baseline - m.metrics(primary).cap_height, 100);
        assert_eq!(
            stack_height(primary, secondary, 6, &m),
            second_baseline - 100
        );
    }

    #[test]
    fn centred_capitals_leave_the_same_room_above_and_below() {
        let area = Rect::new(0, 10, 100, 48);
        let baseline = cap_center_y(area, F, &FakeMeasure);
        let cap = FakeMeasure.metrics(F).cap_height;
        assert_eq!(baseline - cap - area.y, area.bottom() - baseline);
    }
}
