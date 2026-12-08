//! A section heading with the family's only ornament (`design/system/components/SectionTitle`):
//! an accent square, a thin rule and a hollow end square.

use fx_draw::{Frame, Measure, Rect, Weight};
use fx_tokens::{scale, TextStyle, Theme, DATA, TITLE};

use crate::common::{label, run, text_width};

/// 1.25rem 800 in capitals with 0.04em of tracking.
const STYLE: TextStyle = TextStyle {
    tracking_milli_em: 40,
    ..TITLE.sized(20, Weight::ExtraBold)
};

/// A heading, and optionally a value after it.
#[derive(Debug, Clone, Copy)]
pub struct SectionTitle<'a> {
    /// The title.
    pub title: &'a str,
    /// A value right after it ("7 of 12").
    pub value: Option<&'a str>,
}

impl SectionTitle<'_> {
    /// Draws it across `area`.
    pub fn draw<T>(&self, f: &mut Frame<T>, m: &dyn Measure, t: &Theme, area: Rect) {
        let p = &t.palette;
        let (side, gap) = (t.rem(0.5), t.px(scale::SPACE_1));
        let y = area.y + (area.h - side) / 2;
        f.list.fill(Rect::new(area.x, y, side, side), p.accent_text);
        let end = Rect::new(area.right() - side, y, side, side);
        f.list.outline(end, t.px(scale::STROKE_SEPARATOR), p.line);
        let mut x = area.x + side + gap;
        let room = end.x - gap - x;
        let width = text_width(&mut f.list, m, t, self.title, STYLE).min(room);
        let title = Rect::new(x, area.y, width, area.h);
        label(&mut f.list, title, self.title, STYLE, run(t, STYLE, p.text));
        x += width + gap;
        if let Some(value) = self.value {
            let width = m.width(value, t.font(DATA)).min(end.x - gap - x);
            let spot = Rect::new(x, area.y, width, area.h);
            f.list.text(spot, value, run(t, DATA, p.text_secondary));
            x += width.max(0) + gap;
        }
        let line = t.px(scale::STROKE_SEPARATOR);
        let rule = Rect::new(x, area.y + area.h / 2, end.x - gap - x, line);
        f.list.fill(rule, p.line);
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::testing::*;

    fn title<'a>(text: &'a str) -> SectionTitle<'a> {
        SectionTitle {
            title: text,
            value: Some("7 of 12"),
        }
    }

    #[test]
    fn it_has_a_square_a_rule_and_a_hollow_square() {
        let area = Rect::new(0, 0, 640, 32);
        let f = frame(|f| title("Files touched").draw(f, &M, &dark(), area));
        let p = dark().palette;
        let squares = f.list.fills().filter(|f| f.1 == p.accent_text).count();
        assert_eq!(squares, 1);
        // Four sides of the hollow square and the rule.
        assert_eq!(f.list.fills().filter(|f| f.1 == p.line).count(), 5);
        assert!(f.list.find_text("FILES TOUCHED").is_some());
    }

    #[test]
    fn a_long_label_is_shortened_not_overflowed() {
        fits_at_every_scale(20.0, 2.0, |f, t, area| title(LONG).draw(f, &M, t, area));
    }
}
