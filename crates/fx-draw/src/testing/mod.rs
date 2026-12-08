//! Helpers for tests, behind the `testing` feature: a measurer with round numbers and ways to
//! look into a draw list.

mod reference;

pub use reference::reference_lists;

use crate::{Draw, DrawList, Font, Measure, Metrics, Rect, Rgba, TextRun};

/// Every letter is half as wide as the size of the font, plus its tracking. Ascent 0.8, descent
/// 0.2 and capitals 0.7 of the size.
#[derive(Debug, Clone, Copy, Default)]
pub struct FakeMeasure;

fn of(font: Font, fraction: f32) -> i32 {
    (f32::from(font.size_px) * fraction).round() as i32
}

impl Measure for FakeMeasure {
    fn width(&self, text: &str, font: Font) -> i32 {
        let each = f32::from(font.size_px) * (0.5 + f32::from(font.tracking) / 1000.0);
        (text.chars().count() as f32 * each).round() as i32
    }

    fn metrics(&self, font: Font) -> Metrics {
        Metrics {
            ascent: of(font, 0.8),
            descent: of(font, 0.2),
            cap_height: of(font, 0.7),
        }
    }

    fn wrapped_height(&self, text: &str, font: Font, width: i32, line_height: i32) -> i32 {
        let mut lines = 1;
        let mut used = 0;
        for word in text.split_whitespace() {
            let w = self.width(word, font);
            let space = if used == 0 { 0 } else { self.width(" ", font) };
            if used > 0 && used + space + w > width {
                lines += 1;
                used = w;
            } else {
                used += space + w;
            }
        }
        lines * line_height
    }
}

impl DrawList {
    /// Every text in paint order, with its area and how it is set.
    pub fn texts(&self) -> impl Iterator<Item = (Rect, &str, TextRun)> {
        self.items().filter_map(|item| match item {
            Draw::Text { area, span, run } => Some((*area, self.str(*span), *run)),
            _ => None,
        })
    }

    /// The area of the first text equal to `text`.
    pub fn find_text(&self, text: &str) -> Option<Rect> {
        self.texts().find(|t| t.1 == text).map(|t| t.0)
    }

    /// The fills in paint order.
    pub fn fills(&self) -> impl Iterator<Item = (Rect, Rgba)> + '_ {
        self.items().filter_map(|item| match item {
            Draw::Fill { area, color } => Some((*area, *color)),
            _ => None,
        })
    }

    /// Whether anything is painted in this colour.
    pub fn uses(&self, color: Rgba) -> bool {
        self.items().any(|item| match item {
            Draw::Text { run, .. } => run.color == color,
            Draw::Fill { color: c, .. }
            | Draw::Icon { color: c, .. }
            | Draw::Disc { color: c, .. }
            | Draw::Shape { color: c, .. } => *c == color,
        })
    }

    /// Whether anything reaches outside `bounds` (areas, not ink). A text placed by its
    /// baseline may reach above or below with its accents, so only its sides count.
    pub fn leaves(&self, bounds: Rect) -> bool {
        let sides = |r: Rect| r.x < bounds.x || r.right() > bounds.right();
        let out = |r: Rect| sides(r) || r.y < bounds.y || r.bottom() > bounds.bottom();
        self.items().any(|item| match item {
            Draw::Fill { area, .. } | Draw::Icon { area, .. } | Draw::Disc { area, .. } => {
                out(*area)
            }
            Draw::Text { area, run, .. } => match run.valign {
                crate::VAlign::Top => sides(*area),
                crate::VAlign::Center => out(*area),
            },
            Draw::Shape { span, .. } => self.shape_points(*span).iter().any(|p| {
                p[0] < bounds.x as f32 - 0.5
                    || p[0] > bounds.right() as f32 + 0.5
                    || p[1] < bounds.y as f32 - 0.5
                    || p[1] > bounds.bottom() as f32 + 0.5
            }),
        })
    }
}
