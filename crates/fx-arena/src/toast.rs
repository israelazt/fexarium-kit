//! A confirmation that appears and leaves on its own (`design/system/components/Toast`). The app
//! keeps it for [`Toast::lifetime`]; a new one replaces the one before.

use std::time::Duration;

use fx_draw::{AccessState, Frame, Measure, Rect, Role};
use fx_tokens::{motion, scale, Theme, TOAST};

use crate::common::run;

/// A short notice, in inverted colours, above everything. It takes no clicks and no focus.
#[derive(Debug, Clone, Copy)]
pub struct Toast<'a> {
    /// What happened.
    pub text: &'a str,
}

impl Toast<'_> {
    /// How long it stays.
    pub fn lifetime(gaming: bool) -> Duration {
        let ms = if gaming {
            motion::TOAST_GAMING_MS
        } else {
            motion::TOAST_MS
        };
        Duration::from_millis(u64::from(ms))
    }

    /// Where it goes in a window: centred, 6rem from the top.
    pub fn area(&self, m: &dyn Measure, t: &Theme, window: Rect) -> Rect {
        let pad = t.px(scale::SPACE_2);
        let w = (m.width(self.text, t.font(TOAST)) + 2 * pad).min(window.w - 2 * pad);
        let h = t.px(scale::HEIGHT_MEDIUM);
        Rect::new(
            window.x + (window.w - w) / 2,
            window.y + t.px(scale::SPACE_6),
            w,
            h,
        )
    }

    /// Draws it over `window`.
    pub fn draw<T>(&self, f: &mut Frame<T>, m: &dyn Measure, t: &Theme, window: Rect) {
        let area = self.area(m, t, window);
        f.floating(|f| {
            f.list.fill(area, t.palette.text);
            let inner = area.inset_x(t.px(scale::SPACE_2));
            f.list
                .text(inner, self.text, run(t, TOAST, t.palette.panel).center());
            f.announce(area, Role::Status, self.text, AccessState::default());
        });
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::testing::*;

    const WINDOW: Rect = Rect::new(0, 0, 960, 540);

    fn drawn(text: &str) -> Out {
        frame(|f| Toast { text }.draw(f, &M, &dark(), WINDOW))
    }

    #[test]
    fn it_is_centred_six_rem_from_the_top_in_inverted_colours() {
        let f = drawn("Take saved");
        let (area, color) = f.list.fills().next().unwrap();
        assert_eq!((area.y, color), (96, dark().palette.text));
        assert!(((area.x - WINDOW.x) - (WINDOW.right() - area.right())).abs() <= 1);
        assert!(f.list.uses(dark().palette.panel));
    }

    #[test]
    fn it_takes_no_clicks_and_is_above_everything() {
        let f = drawn("Take saved");
        assert!(f.hits.is_empty() && f.list.base.is_empty());
    }

    #[test]
    fn a_long_label_is_shortened_not_overflowed() {
        assert!(!drawn(LONG).list.leaves(WINDOW));
    }

    #[test]
    fn it_says_its_name_and_state_to_assistive_tech() {
        let f = drawn("Take saved");
        let (name, role, _) = first_node(&f);
        assert_eq!((name, role), ("Take saved", Role::Status));
    }
}
