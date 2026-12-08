//! A small status or type label (`design/system/components/Badge`).

use fx_draw::{Frame, Measure, Rect};
use fx_tokens::{scale, Theme, DATA};

use crate::common::run;

/// What the badge means.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub enum BadgeKind {
    /// A 1 px border in `line`.
    #[default]
    Neutral,
    /// On the warning band.
    Warning,
    /// A highlighted type, in the accent.
    Highlight,
    /// Retired: dim. The caller strikes the title it goes with.
    Retired,
}

/// An icon and a word.
#[derive(Debug, Clone, Copy)]
pub struct Badge<'a> {
    /// The word.
    pub label: &'a str,
    /// A Lucide glyph.
    pub icon: char,
    /// What it means.
    pub kind: BadgeKind,
}

impl Badge<'_> {
    /// Its size: `(width, height)`.
    pub fn size(&self, m: &dyn Measure, t: &Theme) -> (i32, i32) {
        let pad = t.px(scale::SPACE_0_5);
        let width = 2 * pad + t.px(scale::ICON_SMALL) + pad + m.width(self.label, t.font(DATA));
        (width, t.px(scale::HEIGHT_STATUS))
    }

    /// Draws it in `area`, normally of [`size`](Self::size).
    pub fn draw<T>(&self, f: &mut Frame<T>, _m: &dyn Measure, t: &Theme, area: Rect) {
        let p = &t.palette;
        let line = t.px(scale::STROKE_SEPARATOR);
        let ink = match self.kind {
            BadgeKind::Neutral | BadgeKind::Retired => {
                f.list.outline(area, line, p.line);
                p.text_secondary
            }
            BadgeKind::Warning => {
                f.list.fill(area, p.band);
                p.warning_text
            }
            BadgeKind::Highlight => {
                f.list.outline(area, line, p.accent_text);
                p.accent_text
            }
        };
        let pad = t.px(scale::SPACE_0_5);
        let (icon, rest) = area.inset_x(pad).split_left(t.px(scale::ICON_SMALL));
        f.list.icon(icon, self.icon, t.icon(scale::ICON_SMALL), ink);
        f.list
            .text(rest.split_left(pad).1, self.label, run(t, DATA, ink));
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::testing::*;

    fn badge(label: &str, kind: BadgeKind) -> Badge<'_> {
        Badge {
            label,
            icon: fx_assets::icons::HOURGLASS,
            kind,
        }
    }

    #[test]
    fn it_is_two_rem_tall_and_as_wide_as_what_it_says() {
        let t = dark();
        let (w, h) = badge("Stale", BadgeKind::Neutral).size(&M, &t);
        assert_eq!((w, h), (8 + 16 + 8 + 40 + 8, 32));
    }

    #[test]
    fn each_kind_has_its_colours() {
        let p = dark().palette;
        let draw = |kind| {
            let area = Rect::new(0, 0, 96, 32);
            frame(|f| badge("Stale", kind).draw(f, &M, &dark(), area))
        };
        assert!(draw(BadgeKind::Neutral).list.uses(p.line));
        assert!(draw(BadgeKind::Warning).list.uses(p.band));
        assert!(draw(BadgeKind::Highlight).list.uses(p.accent_text));
    }

    #[test]
    fn a_long_label_is_shortened_not_overflowed() {
        fits_at_every_scale(8.0, 2.0, |f, t, area| {
            badge(LONG, BadgeKind::Warning).draw(f, &M, t, area);
        });
    }
}
