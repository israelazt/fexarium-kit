//! The footer with the primary action and its companions. In a narrow window it takes two rows
//! instead of cutting an action.

use fx_arena::{text_width, PrimaryAction, SecondaryButton, State};
use fx_draw::{Frame, Measure, Rect};
use fx_tokens::{scale, Theme, ACTION, DATA, TITLE};

use crate::frame::footer_height;

/// The actions of a screen.
#[derive(Debug, Clone, Copy)]
pub struct ActionFooter<'a, T> {
    /// The one primary action.
    pub primary: PrimaryAction<'a, T>,
    /// The supporting ones.
    pub secondary: &'a [SecondaryButton<'a, T>],
    /// The action under the pointer: 0 is the primary, then the secondary ones.
    pub hover: Option<usize>,
    /// How long the pointer has been there, for the lift.
    pub hover_ms: u32,
    /// The action with the keyboard focus, numbered like `hover`.
    pub focus: Option<usize>,
}

impl<T: Clone> ActionFooter<'_, T> {
    /// The width that shows one action whole: padding, icon and its longest text.
    fn natural(
        f: &mut Frame<T>,
        m: &dyn Measure,
        t: &Theme,
        title: i32,
        hint: Option<&str>,
        icon: bool,
    ) -> i32 {
        let hint = hint.map_or(0, |h| text_width(&mut f.list, m, t, h, DATA));
        let icon = if icon {
            t.px(scale::ICON_LARGE) + t.px(scale::SPACE_1)
        } else {
            0
        };
        title.max(hint) + icon + 2 * t.px(scale::SPACE_2)
    }

    fn primary_width(&self, f: &mut Frame<T>, m: &dyn Measure, t: &Theme) -> i32 {
        let p = &self.primary;
        let title = text_width(&mut f.list, m, t, p.title, ACTION);
        let icon = p.icon != fx_arena::ActionIcon::None;
        Self::natural(f, m, t, title, p.hint, icon).max(t.rem(18.0))
    }

    /// The widest secondary action: they all take the same width.
    fn secondary_width(&self, f: &mut Frame<T>, m: &dyn Measure, t: &Theme) -> i32 {
        let mut widest = 0;
        for button in self.secondary {
            let title = text_width(&mut f.list, m, t, button.title, TITLE);
            let icon = button.icon.is_some();
            widest = widest.max(Self::natural(f, m, t, title, button.hint, icon));
        }
        widest
    }

    /// 1 or 2: how many rows it needs in `width`. `scratch` is only used to measure.
    pub fn rows(&self, scratch: &mut Frame<T>, m: &dyn Measure, t: &Theme, width: i32) -> u8 {
        let count = self.secondary.len() as i32;
        let wanted = self.primary_width(scratch, m, t)
            + count * (self.secondary_width(scratch, m, t) + t.px(scale::SPACE_0_5));
        if count == 0 || wanted <= width {
            1
        } else {
            2
        }
    }

    /// The height it needs for `rows`.
    pub fn height(t: &Theme, rows: u8) -> i32 {
        footer_height(t, rows)
    }

    fn state(&self, i: usize) -> State {
        State {
            hover: self.hover == Some(i),
            hover_ms: self.hover_ms,
            focused: self.focus == Some(i),
            ..State::IDLE
        }
    }

    /// Draws it in the footer slot, one row or two according to its height.
    pub fn draw(&self, f: &mut Frame<T>, m: &dyn Measure, t: &Theme, area: Rect) {
        let gap = t.px(scale::SPACE_0_5);
        let row = t.px(scale::HEIGHT_PRIMARY);
        let two = area.h >= footer_height(t, 2);
        let count = self.secondary.len() as i32;
        let (primary, others) = if two {
            let (top, rest) = area.split_top(row);
            (top, rest.split_top(gap).1)
        } else {
            let one = self.secondary_width(f, m, t);
            let others_w = (count * (one + gap)).min(area.w);
            let (others, primary) = area.split_right(others_w);
            (primary, others.split_left(gap.min(others.w)).1)
        };
        self.primary.draw(f, m, t, primary, self.state(0));
        for (i, button) in self.secondary.iter().enumerate() {
            let at = |n: i32| (others.w + gap) * n / count.max(1);
            let n = i as i32;
            let spot = Rect::new(others.x + at(n), others.y, at(n + 1) - at(n) - gap, row);
            button.draw(f, m, t, spot, self.state(i + 1));
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use fx_arena::{ActionIcon, ButtonSize};
    use fx_draw::testing::FakeMeasure;

    const SECONDARY: [SecondaryButton<'static, u32>; 2] = [
        SecondaryButton {
            title: "Export",
            hint: Some("Ctrl+E"),
            icon: None,
            size: ButtonSize::Large,
            target: 2,
        },
        SecondaryButton {
            title: "Discard",
            hint: None,
            icon: None,
            size: ButtonSize::Large,
            target: 3,
        },
    ];

    fn footer() -> ActionFooter<'static, u32> {
        ActionFooter {
            primary: PrimaryAction {
                title: "Record",
                hint: Some("Space"),
                icon: ActionIcon::Record,
                recording: false,
                target: 1,
            },
            secondary: &SECONDARY,
            hover: None,
            hover_ms: 0,
            focus: None,
        }
    }

    fn drawn(width: i32) -> (u8, Frame<u32>, Rect) {
        let t = Theme::dark(1.0);
        let rows = footer().rows(&mut Frame::default(), &FakeMeasure, &t, width);
        let area = Rect::new(0, 0, width, ActionFooter::<u32>::height(&t, rows));
        let mut f = Frame::default();
        footer().draw(&mut f, &FakeMeasure, &t, area);
        (rows, f, area)
    }

    #[test]
    fn a_wide_footer_is_one_row_with_the_primary_taking_the_room() {
        let (rows, f, area) = drawn(1200);
        assert_eq!(rows, 1);
        let [a, b, c] = [0, 1, 2].map(|i| f.hits[i].area);
        assert!(a.w > b.w && b.w == c.w);
        assert!(a.right() < b.x && b.right() < c.x);
        assert_eq!(c.right(), area.right());
    }

    #[test]
    fn a_narrow_footer_wraps_instead_of_cutting() {
        let (rows, f, area) = drawn(520);
        assert_eq!(rows, 2);
        assert_eq!(f.hits.len(), 3, "no action is dropped");
        let [a, b, c] = [0, 1, 2].map(|i| f.hits[i].area);
        assert_eq!(a.w, area.w);
        assert!(b.y > a.bottom() && b.y == c.y && c.right() == area.right());
        assert!(!f.list.leaves(area));
    }
}
