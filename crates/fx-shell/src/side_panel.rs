//! A column at the right that shows and hides (`design/system/components/SidePanel`). Opening
//! only changes the width of its slot: the content keeps its own width and slides in from the
//! window's edge, so its text never reflows.

use fx_arena::{label, motion, IconButton, IconKind, State};
use fx_assets::icons;
use fx_draw::{Frame, Measure, Rect, TextRun};
use fx_tokens::{scale, Theme, TITLE};

use crate::SideWidth;

/// The width of the slot when the panel is `open` between 0 and 1 of the way, with the design
/// system's curve. The app moves `open` over 220 ms.
pub fn side_width(t: &Theme, full: SideWidth, open: f32) -> SideWidth {
    let width = full.px(t) as f32 * motion::ease(open);
    SideWidth::Px(width.round() as i32)
}

/// The panel and its heading.
#[derive(Debug, Clone, Copy)]
pub struct SidePanel<'a, T> {
    /// The heading.
    pub title: &'a str,
    /// The accessible name of the button that hides it.
    pub hide_name: &'a str,
    /// Its full width.
    pub width: SideWidth,
    /// What the hide button asks for.
    pub target: T,
}

impl<T: Clone> SidePanel<'_, T> {
    /// Draws it in the side slot and returns where the content goes, at its full width. Draw
    /// nothing there if the slot is empty.
    pub fn draw(
        &self,
        f: &mut Frame<T>,
        m: &dyn Measure,
        t: &Theme,
        slot: Rect,
        hide: State,
    ) -> Rect {
        if slot.is_empty() {
            return slot;
        }
        let panel = Rect::new(slot.x, slot.y, self.width.px(t), slot.h);
        f.list.fill(panel, t.palette.panel);
        let (head, content) = panel.split_top(t.px(scale::HEIGHT_MEDIUM));
        let inner = head.inset_x(t.px(scale::SPACE_2));
        let side = t.px(scale::HEIGHT_STATUS);
        let (button, title) = inner.split_right(side);
        let title = Rect::new(title.x, title.y, title.w - t.px(scale::SPACE_1), title.h);
        let run = TextRun::new(t.font(TITLE), t.palette.text);
        label(&mut f.list, title, self.title, TITLE, run);
        let close = IconButton {
            kind: IconKind::App(icons::CHEVRONS_RIGHT),
            name: self.hide_name,
            target: self.target.clone(),
        };
        let spot = Rect::new(button.x, head.y + (head.h - side) / 2, side, side);
        close.draw(f, m, t, spot, hide);
        content
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use fx_draw::testing::FakeMeasure;

    fn drawn(open: f32) -> (Frame<u32>, Rect) {
        let t = Theme::dark(1.0);
        let width = side_width(&t, SideWidth::List, open).px(&t);
        let slot = Rect::new(960 - width, 72, width, 400);
        let panel = SidePanel {
            title: "Takes",
            hide_name: "Hide takes",
            width: SideWidth::List,
            target: 1,
        };
        let mut f = Frame::default();
        let content = panel.draw(&mut f, &FakeMeasure, &t, slot, State::IDLE);
        (f, content)
    }

    #[test]
    fn opening_the_side_panel_does_not_reflow_its_text() {
        let (half, half_content) = drawn(0.3);
        let (full, full_content) = drawn(1.0);
        assert_eq!(half_content.w, full_content.w);
        assert_eq!(full_content.w, 352);
        let title = |f: &Frame<u32>| f.list.find_text("TAKES").map(|t| t.w);
        assert_eq!(title(&half), title(&full));
    }

    #[test]
    fn a_closed_panel_draws_nothing() {
        let (f, _) = drawn(0.0);
        assert_eq!(f.list.items().count(), 0);
        assert!(f.hits.is_empty());
    }

    #[test]
    fn the_hide_button_says_its_name() {
        let (f, _) = drawn(1.0);
        assert_eq!(f.name_of(&f.access[0]), "Hide takes");
    }
}
