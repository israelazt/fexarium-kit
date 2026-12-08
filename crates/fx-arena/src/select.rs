//! A drop-down for many options (`design/system/components/Select`). The app decides whether it
//! is open; the list is drawn above everything.

use fx_assets::icons;
use fx_draw::{AccessState, Frame, Measure, Rect, Role};
use fx_tokens::{scale, Theme, BODY};

use crate::common::{run, Choice};
use crate::field::{boxed, labelled, labelled_height};
use crate::{focus_outline, ListRow, State};

/// A closed or open drop-down.
#[derive(Debug, Clone, Copy)]
pub struct Select<'a, T> {
    /// The visible label above, if any.
    pub label: Option<&'a str>,
    /// Its name for screen readers.
    pub name: &'a str,
    /// The options.
    pub options: &'a [Choice<'a, T>],
    /// The chosen one.
    pub selected: usize,
    /// Whether the list shows.
    pub open: bool,
    /// The option under the pointer.
    pub hover: Option<usize>,
    /// What a press on the box means: open or close.
    pub target: T,
}

impl<T: Clone> Select<'_, T> {
    /// The narrowest it should be.
    pub fn min_width(t: &Theme) -> i32 {
        t.rem(16.0)
    }

    /// The height of the box with its label.
    pub fn height(&self, t: &Theme) -> i32 {
        labelled_height(t, self.label.is_some())
    }

    /// Draws the box in `area` and, if open, the list under it.
    pub fn draw(&self, f: &mut Frame<T>, m: &dyn Measure, t: &Theme, area: Rect, state: State) {
        let state = state.effective();
        let outer = labelled(&mut f.list, t, area, self.label);
        let inner = boxed(&mut f.list, t, outer);
        let side = t.px(scale::ICON_SMALL);
        let (chevron, text) = inner.split_right(side);
        let p = &t.palette;
        f.list.icon(
            chevron,
            icons::CHEVRON_DOWN,
            t.icon(scale::ICON_SMALL),
            p.text,
        );
        let value = self.options.get(self.selected).map_or("", |o| o.label);
        let text = Rect::new(text.x, text.y, text.w - t.px(scale::SPACE_0_5), text.h);
        f.list.text(text, value, run(t, BODY, p.text));
        if state.focused {
            focus_outline(&mut f.list, outer, p.text, t);
        }
        if state.enabled {
            f.hit(outer, self.target.clone());
        }
        let node = AccessState {
            disabled: !state.enabled,
            pressed: self.open,
            ..AccessState::default()
        };
        f.announce(outer, Role::Button, self.name, node);
        if self.open && state.enabled {
            self.list(f, m, t, outer);
        }
    }

    fn list(&self, f: &mut Frame<T>, m: &dyn Measure, t: &Theme, outer: Rect) {
        let row = ListRow::<T>::height(t, true);
        let line = t.px(scale::STROKE_FIELD);
        let height = row * self.options.len() as i32 + 2 * line;
        let area = Rect::new(outer.x, outer.bottom(), outer.w, height);
        f.floating(|f| {
            f.list.fill(area, t.palette.panel);
            f.list.outline(area, line, t.palette.border);
            self.rows(f, m, t, area.inset(line), row);
        });
    }

    fn rows(&self, f: &mut Frame<T>, m: &dyn Measure, t: &Theme, area: Rect, row: i32) {
        for (i, option) in self.options.iter().enumerate() {
            let spot = Rect::new(area.x, area.y + row * i as i32, area.w, row);
            let state = State {
                hover: self.hover == Some(i),
                enabled: option.enabled,
                ..State::IDLE
            };
            let item = ListRow {
                name: option.label,
                detail: None,
                trailing: None,
                icon: None,
                current: i == self.selected,
                dense: true,
                target: option.target.clone(),
            };
            item.draw(f, m, t, spot, state);
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::testing::*;

    const OPTIONS: [Choice<'static, u32>; 2] = [
        Choice {
            label: "Built-in microphone",
            target: 10,
            enabled: true,
        },
        Choice {
            label: "USB microphone",
            target: 11,
            enabled: true,
        },
    ];

    fn select(open: bool) -> Select<'static, u32> {
        Select {
            label: None,
            name: "Microphone",
            options: &OPTIONS,
            selected: 1,
            open,
            hover: None,
            target: 1,
        }
    }

    fn drawn(open: bool, state: State) -> Out {
        let area = Rect::new(0, 0, 256, 48);
        frame(|f| select(open).draw(f, &M, &dark(), area, state))
    }

    #[test]
    fn the_open_select_is_drawn_above_everything() {
        assert!(drawn(false, State::IDLE).list.floating.is_empty());
        let f = drawn(true, State::IDLE);
        assert!(!f.list.floating.is_empty());
        assert_eq!(fx_draw::hit_at(&f.hits, 20, 48 + 40), Some(11));
        assert!(f.list.texts().any(|t| t.1 == "Built-in microphone"));
    }

    #[test]
    fn what_is_drawn_after_an_open_select_stays_below_it() {
        let mut f = drawn(true, State::IDLE);
        let before = f.list.base.len();
        f.list.fill(Rect::new(0, 60, 10, 10), dark().palette.text);
        assert_eq!(f.list.base.len(), before + 1);
    }

    #[test]
    fn a_long_label_is_shortened_not_overflowed() {
        fits_at_every_scale(16.0, 3.0, |f, t, area| {
            select(false).draw(f, &M, t, area, State::FOCUSED);
        });
    }

    #[test]
    fn it_says_its_name_and_state_to_assistive_tech() {
        let f = drawn(true, State::IDLE);
        assert_eq!(first_node(&f).0, "Microphone");
        assert!(f.access[2].state.current);
    }
}
