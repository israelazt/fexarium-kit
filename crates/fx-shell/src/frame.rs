//! Cuts a window into slots. The pieces never touch: the background shows between them.

use fx_draw::Rect;
use fx_tokens::{scale, Theme};

/// The width of the side panel.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum SideWidth {
    /// 22rem, for lists.
    List,
    /// 30rem, for details.
    Detail,
    /// A width in physical pixels, while it opens or closes.
    Px(i32),
}

impl SideWidth {
    /// The width in physical pixels.
    pub fn px(self, t: &Theme) -> i32 {
        match self {
            Self::List => t.rem(22.0),
            Self::Detail => t.rem(30.0),
            Self::Px(width) => width,
        }
    }
}

/// Which pieces the window has.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub struct Parts {
    /// The header. Leave it out in full screen.
    pub header: bool,
    /// The status bar at the bottom.
    pub status_bar: bool,
    /// Rows of the action footer: 0 for none. Ask
    /// [`ActionFooter::rows`](crate::ActionFooter::rows).
    pub footer: u8,
    /// A panel at the right.
    pub side_panel: Option<SideWidth>,
}

/// Where each piece goes. A slot that was not asked for is empty.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct ShellSlots {
    /// The whole window.
    pub window: Rect,
    /// The header.
    pub header: Rect,
    /// The app's content.
    pub body: Rect,
    /// The side panel.
    pub side: Rect,
    /// The action footer.
    pub footer: Rect,
    /// The status bar.
    pub status: Rect,
    /// Minimise, maximise and close; empty without a header.
    pub buttons: [Rect; 3],
    /// How far from an edge the window can still be resized.
    pub resize_border: i32,
}

/// Logical width of the resize border.
const RESIZE_BORDER: f32 = 6.0;

/// The height of a footer of `rows` rows.
pub(crate) fn footer_height(t: &Theme, rows: u8) -> i32 {
    let rows = i32::from(rows);
    rows * t.px(scale::HEIGHT_PRIMARY) + (rows - 1).max(0) * t.px(scale::SPACE_0_5)
}

/// Cuts `area`, the whole window, into slots.
pub fn frame(area: Rect, t: &Theme, parts: Parts) -> ShellSlots {
    let gap = t.px(scale::SPACE_0_5);
    let empty = Rect::new(area.x, area.y, 0, 0);
    let mut rest = area;
    let mut take_top = |height: i32| {
        let (piece, below) = rest.split_top(height);
        rest = below.split_top(gap).1;
        piece
    };
    let header = if parts.header {
        take_top(t.px(scale::HEIGHT_MEDIUM))
    } else {
        empty
    };
    let mut take_bottom = |height: i32| {
        let (piece, above) = rest.split_bottom(height);
        rest = above.split_bottom(gap).1;
        piece
    };
    let status = if parts.status_bar {
        take_bottom(t.px(scale::HEIGHT_STATUS))
    } else {
        empty
    };
    let footer = if parts.footer > 0 {
        take_bottom(footer_height(t, parts.footer))
    } else {
        empty
    };
    let (mut side, mut body) = (empty, rest);
    if let Some(width) = parts.side_panel.map(|w| w.px(t)).filter(|&w| w > 0) {
        let (right, left) = rest.split_right(width);
        side = right;
        body = left.split_right(gap).1;
    }
    ShellSlots {
        window: area,
        header,
        body,
        side,
        footer,
        status,
        buttons: window_button_rects(header, t),
        resize_border: t.px(RESIZE_BORDER),
    }
}

/// The three window buttons: 46 × 32 px each, together, at the top right of the header.
pub(crate) fn window_button_rects(header: Rect, t: &Theme) -> [Rect; 3] {
    if header.is_empty() {
        return [Rect::new(header.x, header.y, 0, 0); 3];
    }
    let w = t.px(scale::WINDOW_BUTTON_WIDTH);
    let h = t.px(scale::HEIGHT_STATUS);
    [3, 2, 1].map(|from_right| Rect::new(header.right() - from_right * w, header.y, w, h))
}

#[cfg(test)]
mod tests {
    use super::*;

    const ALL: Parts = Parts {
        header: true,
        status_bar: true,
        footer: 1,
        side_panel: Some(SideWidth::List),
    };

    fn apart(a: Rect, b: Rect) -> bool {
        a.right() < b.x || b.right() < a.x || a.bottom() < b.y || b.bottom() < a.y
    }

    #[test]
    fn pieces_never_touch() {
        for (w, h, scale) in [(960, 540, 1.0), (2560, 1440, 1.0), (2560, 1440, 1.5)] {
            let t = Theme::dark(scale);
            let s = frame(Rect::new(0, 0, w, h), &t, ALL);
            let pieces = [s.header, s.body, s.side, s.footer, s.status];
            for (i, a) in pieces.iter().enumerate() {
                assert!(!a.is_empty(), "{i} is empty at {w}x{h} {scale}");
                for b in &pieces[i + 1..] {
                    assert!(apart(*a, *b), "{a:?} touches {b:?}");
                }
            }
        }
    }

    #[test]
    fn what_is_not_asked_for_takes_no_room() {
        let window = Rect::new(0, 0, 960, 540);
        let s = frame(window, &Theme::dark(1.0), Parts::default());
        assert_eq!(s.body, window);
        assert!(s.header.is_empty() && s.side.is_empty() && s.footer.is_empty());
        assert!(s.buttons.iter().all(|b| b.is_empty()));
    }

    #[test]
    fn window_buttons_are_46_by_32_and_touch() {
        let window = Rect::new(0, 0, 960, 540);
        let [a, b, c] = frame(window, &Theme::dark(1.0), ALL).buttons;
        assert!([a, b, c].iter().all(|r| (r.w, r.h, r.y) == (46, 32, 0)));
        assert_eq!((a.right(), b.right(), c.right()), (b.x, c.x, 960));
    }
}
