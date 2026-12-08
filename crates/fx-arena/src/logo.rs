//! An app's mark (`design/system/components/Logo`): the only piece with diagonals. The kit has no
//! logos of its own; an app makes its art with `tools/svg_points.py`.

use fx_draw::{Frame, Rect, Rgba};
use fx_tokens::Theme;

/// The largest logical height at which the compact art is used.
const COMPACT_UP_TO: f32 = 32.0;

/// Which colour a polygon takes.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Ink {
    /// The letterform, in `logo`.
    Letter,
    /// The stripes, in `accent_text`.
    Stripe,
}

/// The polygons of a logo, in the units of its drawing.
#[derive(Debug, Clone, Copy)]
pub struct LogoArt {
    /// Width of the drawing.
    pub width: f32,
    /// Height of the drawing.
    pub height: f32,
    /// Each polygon and its ink.
    pub parts: &'static [(&'static [[f32; 2]], Ink)],
}

/// How it is coloured.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum LogoInk {
    /// Letterform and stripes in the theme's colours.
    Theme,
    /// A single ink.
    Mono(Rgba),
}

/// A logo with its two drawings.
#[derive(Debug, Clone, Copy)]
pub struct Logo<'a> {
    /// For heights above 32 px.
    pub full: &'a LogoArt,
    /// For 16 to 32 px.
    pub compact: &'a LogoArt,
    /// The colours.
    pub ink: LogoInk,
}

impl Logo<'_> {
    fn art(&self, t: &Theme, height: i32) -> &LogoArt {
        if height as f32 / t.scale > COMPACT_UP_TO + 0.5 {
            self.full
        } else {
            self.compact
        }
    }

    /// The width it takes at `height` physical pixels.
    pub fn width(&self, t: &Theme, height: i32) -> i32 {
        let art = self.art(t, height);
        (art.width * height as f32 / art.height.max(1.0)).ceil() as i32
    }

    /// Draws it with its top left at (`x`, `y`) and returns the area it takes.
    pub fn draw<T>(&self, f: &mut Frame<T>, t: &Theme, x: i32, y: i32, height: i32) -> Rect {
        let art = self.art(t, height);
        let scale = height as f32 / art.height.max(1.0);
        for (points, ink) in art.parts {
            let color = match (self.ink, ink) {
                (LogoInk::Mono(color), _) => color,
                (LogoInk::Theme, Ink::Letter) => t.palette.logo,
                (LogoInk::Theme, Ink::Stripe) => t.palette.accent_text,
            };
            let placed = points
                .iter()
                .map(|p| [x as f32 + p[0] * scale, y as f32 + p[1] * scale]);
            f.list.shape_from(placed, color);
        }
        Rect::new(x, y, self.width(t, height), height)
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use fx_draw::Draw;

    const FULL: LogoArt = LogoArt {
        width: 200.0,
        height: 100.0,
        parts: &[
            (
                &[[0.0, 100.0], [40.0, 100.0], [90.0, 0.0], [50.0, 0.0]],
                Ink::Letter,
            ),
            (
                &[[100.0, 100.0], [140.0, 100.0], [200.0, 0.0], [160.0, 0.0]],
                Ink::Stripe,
            ),
        ],
    };
    const COMPACT: LogoArt = LogoArt {
        width: 100.0,
        height: 100.0,
        parts: &[(&[[0.0, 100.0], [100.0, 100.0], [50.0, 0.0]], Ink::Letter)],
    };

    fn logo(ink: LogoInk) -> Logo<'static> {
        Logo {
            full: &FULL,
            compact: &COMPACT,
            ink,
        }
    }

    fn shapes(height: i32, scale: f32) -> usize {
        let mut f: Frame<()> = Frame::default();
        logo(LogoInk::Theme).draw(&mut f, &Theme::dark(scale), 0, 0, height);
        f.list.base.len()
    }

    #[test]
    fn the_compact_logo_is_used_up_to_32_px() {
        assert_eq!(shapes(24, 1.0), 1);
        assert_eq!(shapes(32, 1.0), 1);
        assert_eq!(shapes(33, 1.0), 2);
        assert_eq!(shapes(48, 1.5), 1, "32 logical px at 150 %");
    }

    #[test]
    fn the_logo_stays_in_its_box() {
        let mut f: Frame<()> = Frame::default();
        let area = logo(LogoInk::Theme).draw(&mut f, &Theme::dark(1.0), 10, 20, 64);
        assert_eq!(area, Rect::new(10, 20, 128, 64));
        assert!(!f.list.leaves(area));
    }

    #[test]
    fn mono_uses_one_ink_and_the_theme_uses_two() {
        let t = Theme::dark(1.0);
        let draw = |ink| {
            let mut f: Frame<()> = Frame::default();
            logo(ink).draw(&mut f, &t, 0, 0, 64);
            f.list
        };
        let themed = draw(LogoInk::Theme);
        assert!(themed.uses(t.palette.logo) && themed.uses(t.palette.accent_text));
        let mono = draw(LogoInk::Mono(t.palette.text));
        assert!(mono.items().all(|d| matches!(d, Draw::Shape { color, .. }
            if *color == t.palette.text)));
    }
}
