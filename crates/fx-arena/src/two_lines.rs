//! A primary text with a secondary one under it, and an optional icon at the left: what the
//! actions, rows, banners and panels share.

use fx_draw::text::{stack, stack_height};
use fx_draw::{DrawList, Measure, Rect, Rgba, VAlign};
use fx_tokens::{scale, TextStyle, Theme};

use crate::common::{label, run};

/// What to write.
#[derive(Debug, Clone, Copy)]
pub struct TwoLines<'a> {
    /// The primary text and its style.
    pub primary: (&'a str, TextStyle, Rgba),
    /// The secondary text, its style and colour.
    pub secondary: Option<(&'a str, TextStyle, Rgba)>,
    /// The most lines the secondary text may wrap to.
    pub secondary_lines: u8,
    /// An icon: glyph, logical size and colour.
    pub icon: Option<(char, f32, Rgba)>,
}

/// Where each piece goes.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Placed {
    /// A square for the icon, centred on the block of both texts.
    pub icon: Option<Rect>,
    /// For the primary text, painted from the top.
    pub primary: Rect,
    /// For the secondary text, painted from the top.
    pub secondary: Option<Rect>,
}

fn line_height(t: &Theme) -> i32 {
    // Wrapped secondary text uses a 1.25 line height.
    t.px(f32::from(fx_tokens::DATA.size_px) * 1.25)
}

/// Places the block, centred in height inside `area`.
pub fn place(m: &dyn Measure, t: &Theme, area: Rect, what: &TwoLines<'_>) -> Placed {
    let icon_side = what.icon.map_or(0, |(_, size, _)| t.px(size));
    let text_x = if icon_side > 0 {
        area.x + icon_side + t.px(scale::SPACE_1)
    } else {
        area.x
    };
    let width = area.right() - text_x;
    let first = t.font(what.primary.1);
    let gap = t.px(scale::SPACE_0_35);
    let (block, extra) = match what.secondary {
        Some((text, style, _)) => {
            let second = t.font(style);
            let extra = if what.secondary_lines > 1 {
                let lh = line_height(t);
                let lines = m.wrapped_height(text, second, width, lh) / lh.max(1);
                (lines.clamp(1, i32::from(what.secondary_lines)) - 1) * lh
            } else {
                0
            };
            (stack_height(first, second, gap, m) + extra, extra)
        }
        None => (m.metrics(first).cap_height, 0),
    };
    let top = area.y + (area.h - block) / 2;
    let second_font = what.secondary.map_or(first, |s| t.font(s.1));
    let (a, b) = stack(top, first, second_font, gap, m);
    let across = |r: Rect| Rect::new(text_x, r.y, width, r.h);
    Placed {
        icon: (icon_side > 0)
            .then(|| Rect::new(area.x, top + (block - icon_side) / 2, icon_side, icon_side)),
        primary: across(a),
        secondary: what.secondary.map(|_| {
            let r = across(b);
            Rect::new(r.x, r.y, r.w, r.h + extra)
        }),
    }
}

/// Paints the block where [`place`] put it.
pub fn paint(list: &mut DrawList, t: &Theme, placed: &Placed, what: &TwoLines<'_>) {
    if let (Some(area), Some((glyph, size, color))) = (placed.icon, what.icon) {
        list.icon(area, glyph, t.icon(size), color);
    }
    let (text, style, color) = what.primary;
    let first = run(t, style, color).top();
    label(list, placed.primary, text, style, first);
    if let (Some(area), Some((text, style, color))) = (placed.secondary, what.secondary) {
        let mut second = run(t, style, color);
        second.valign = VAlign::Top;
        if what.secondary_lines > 1 {
            let lh = u16::try_from(line_height(t)).unwrap_or(u16::MAX);
            second = second.wrap(lh, what.secondary_lines);
        }
        label(list, area, text, style, second);
    }
}

/// [`place`] and [`paint`] in one step.
pub fn draw(list: &mut DrawList, m: &dyn Measure, t: &Theme, area: Rect, what: &TwoLines<'_>) {
    let placed = place(m, t, area, what);
    paint(list, t, &placed, what);
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::testing::{dark, M};
    use fx_tokens::{ACTION, DATA};

    const AREA: Rect = Rect::new(0, 0, 400, 96);

    fn lines(icon: bool, secondary_lines: u8) -> TwoLines<'static> {
        let t = dark();
        TwoLines {
            primary: ("Export", ACTION, t.palette.text),
            secondary: Some((
                "one two three four five six seven eight nine ten eleven twelve thirteen",
                DATA,
                t.palette.text,
            )),
            secondary_lines,
            icon: icon.then_some(('x', 32.0, t.palette.text)),
        }
    }

    #[test]
    fn without_an_icon_the_texts_start_at_the_left() {
        let placed = place(&M, &dark(), AREA, &lines(false, 1));
        assert_eq!((placed.icon, placed.primary.x), (None, 0));
        assert_eq!(placed.secondary.map(|r| r.x), Some(0));
    }

    #[test]
    fn the_icon_is_centred_on_the_block_of_both_texts() {
        let t = dark();
        let what = lines(true, 1);
        let placed = place(&M, &t, AREA, &what);
        let icon = placed.icon.unwrap();
        let top = placed.primary.y + M.metrics(t.font(ACTION)).ascent
            - M.metrics(t.font(ACTION)).cap_height;
        let bottom = placed.secondary.unwrap().y + M.metrics(t.font(DATA)).ascent;
        use fx_draw::Measure as _;
        assert!(((icon.y - top) - (bottom - icon.bottom())).abs() <= 1);
        assert_eq!(placed.primary.x, 32 + 16);
    }

    #[test]
    fn a_secondary_text_of_two_lines_moves_the_block_up() {
        let t = dark();
        let one = place(&M, &t, AREA, &lines(false, 1));
        let two = place(&M, &t, AREA, &lines(false, 2));
        assert!(two.primary.y < one.primary.y);
        assert!(two.secondary.unwrap().h > one.secondary.unwrap().h);
    }
}
