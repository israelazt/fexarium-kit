//! A 2rem strip with technical data and passive notices
//! (`design/system/components/StatusBar`).

use fx_arena::{focus_outline, motion, State};
use fx_draw::{AccessState, Frame, Measure, Rect, Role, TextRun};
use fx_tokens::{scale, Theme, DATA};

/// A notice that leads to where its problem is solved.
#[derive(Debug, Clone, Copy)]
pub struct Notice<'a, T> {
    /// What it says.
    pub text: &'a str,
    /// A Lucide glyph.
    pub icon: char,
    /// What a press means to the app.
    pub target: T,
}

/// The status bar.
#[derive(Debug, Clone, Copy)]
pub struct StatusBar<'a, T> {
    /// Index or document data.
    pub left: &'a str,
    /// Connections and times.
    pub right: &'a str,
    /// A clickable notice after the left data.
    pub notice: Option<Notice<'a, T>>,
}

impl<T: Clone> StatusBar<'_, T> {
    /// Draws it in the status slot; `state` is that of the notice.
    pub fn draw(&self, f: &mut Frame<T>, m: &dyn Measure, t: &Theme, area: Rect, state: State) {
        let p = &t.palette;
        f.list.fill(area, p.panel);
        let gap = t.px(scale::SPACE_2);
        let font = t.font(DATA);
        let inner = area.inset_x(gap);
        let right_w = m.width(self.right, font).min(inner.w / 2);
        let (right, rest) = inner.split_right(right_w);
        let run = TextRun::new(font, p.text_secondary);
        f.list.text(right, self.right, run.end());
        let rest = rest.split_right(gap).1;
        let left_w = m.width(self.left, font).min(rest.w);
        let (left, rest) = rest.split_left(left_w);
        f.list.text(left, self.left, run);
        if let Some(notice) = &self.notice {
            self.notice(f, m, t, rest.split_left(gap).1, state, notice);
        }
    }

    fn notice(
        &self,
        f: &mut Frame<T>,
        m: &dyn Measure,
        t: &Theme,
        room: Rect,
        state: State,
        notice: &Notice<'_, T>,
    ) {
        let p = &t.palette;
        let (icon_w, gap) = (t.px(scale::ICON_SMALL), t.px(scale::SPACE_0_5));
        let font = t.font(DATA);
        let width = (icon_w + gap + m.width(notice.text, font)).min(room.w);
        if width <= icon_w + gap {
            return;
        }
        let spot = Rect::new(room.x, room.y, width, room.h);
        let ink = motion::small_hover(p.warning_text, p.panel, state.hover);
        let (icon, text) = spot.split_left(icon_w);
        f.list
            .icon(icon, notice.icon, t.icon(scale::ICON_SMALL), ink);
        f.list
            .text(text.split_left(gap).1, notice.text, TextRun::new(font, ink));
        if state.focused {
            focus_outline(&mut f.list, spot, ink, t);
        }
        f.hit(spot, notice.target.clone());
        f.announce(spot, Role::Button, notice.text, AccessState::default());
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use fx_draw::testing::FakeMeasure;

    fn drawn(width: i32) -> Frame<u32> {
        let bar = StatusBar {
            left: "12,480 files indexed",
            right: "Connected",
            notice: Some(Notice {
                text: "2 files could not be read",
                icon: fx_assets::icons::INFO,
                target: 4,
            }),
        };
        let mut f = Frame::default();
        let area = Rect::new(0, 0, width, 32);
        bar.draw(&mut f, &FakeMeasure, &Theme::dark(1.0), area, State::IDLE);
        f
    }

    #[test]
    fn the_notice_is_a_button_in_the_warning_colour() {
        let f = drawn(960);
        assert!(f.list.uses(Theme::dark(1.0).palette.warning_text));
        assert_eq!(f.hits[0].target, 4);
        assert_eq!(f.name_of(&f.access[0]), "2 files could not be read");
    }

    #[test]
    fn nothing_leaves_a_narrow_bar() {
        for width in [200, 320, 640] {
            let area = Rect::new(0, 0, width, 32);
            assert!(!drawn(width).list.leaves(area), "at {width}");
        }
    }
}
