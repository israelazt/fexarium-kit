//! A selectable row (`design/system/components/ListRow`). The current one has the second panel
//! and the 4 px bar, and is the same size as the others.

use fx_draw::{AccessState, Frame, Measure, Rect, Role};
use fx_tokens::{scale, Theme, DATA, ROW};

use crate::common::{active_bar, run};
use crate::two_lines::{self, TwoLines};
use crate::{focus_outline, motion, State};

/// One row of a list.
#[derive(Debug, Clone, Copy)]
pub struct ListRow<'a, T> {
    /// The name.
    pub name: &'a str,
    /// What goes under it. Not shown in dense rows.
    pub detail: Option<&'a str>,
    /// A value at the right.
    pub trailing: Option<&'a str>,
    /// A Lucide glyph at the left.
    pub icon: Option<char>,
    /// The row being looked at.
    pub current: bool,
    /// 2rem instead of 4rem, for trees.
    pub dense: bool,
    /// What a press means to the app.
    pub target: T,
}

impl<T: Clone> ListRow<'_, T> {
    /// The height of a row.
    pub fn height(t: &Theme, dense: bool) -> i32 {
        t.px(if dense {
            scale::HEIGHT_STATUS
        } else {
            scale::HEIGHT_MEDIUM
        })
    }

    /// Draws it in `area`.
    pub fn draw(&self, f: &mut Frame<T>, m: &dyn Measure, t: &Theme, area: Rect, state: State) {
        let state = state.effective();
        let p = &t.palette;
        let under = if self.current { p.panel2 } else { p.panel };
        f.list.fill(area, under);
        let hover = state.hover && !self.current;
        let ink = motion::small_hover(p.text, under, hover);
        let dim = motion::small_hover(p.text_secondary, under, hover);
        let mut inner = area.inset_x(t.px(scale::SPACE_2));
        if let Some(trailing) = self.trailing {
            let font = t.font(DATA.tabular());
            let width = m.width(trailing, font).min(inner.w / 2);
            let (right, rest) = inner.split_right(width);
            f.list
                .text(right, trailing, run(t, DATA.tabular(), dim).end());
            inner = Rect::new(rest.x, rest.y, rest.w - t.px(scale::SPACE_1), rest.h);
        }
        let name_style = if self.dense { fx_tokens::BODY } else { ROW };
        let what = TwoLines {
            primary: (self.name, name_style, ink),
            secondary: self.detail.filter(|_| !self.dense).map(|d| (d, DATA, dim)),
            secondary_lines: 1,
            icon: self.icon.map(|g| {
                let size = if self.dense {
                    scale::ICON_SMALL
                } else {
                    scale::ICON
                };
                (g, size, ink)
            }),
        };
        two_lines::draw(&mut f.list, m, t, inner, &what);
        if self.current {
            active_bar(&mut f.list, area, t);
        }
        if state.focused {
            focus_outline(&mut f.list, area, ink, t);
        }
        if state.enabled {
            f.hit(area, self.target.clone());
        }
        let node = AccessState {
            current: self.current,
            disabled: !state.enabled,
            ..AccessState::default()
        };
        f.announce(area, Role::ListItem, self.name, node);
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::testing::*;

    fn row(name: &str, current: bool) -> ListRow<'_, u32> {
        ListRow {
            name,
            detail: Some("Ready"),
            trailing: Some("0:42"),
            icon: None,
            current,
            dense: false,
            target: 5,
        }
    }

    fn drawn(current: bool) -> Out {
        let area = Rect::new(0, 0, 352, 64);
        frame(|f| row("Take 3", current).draw(f, &M, &dark(), area, State::IDLE))
    }

    #[test]
    fn the_current_row_is_the_same_size_as_the_others() {
        let (current, other) = (drawn(true), drawn(false));
        assert_eq!(current.hits[0].area, other.hits[0].area);
        assert_eq!(
            current.list.find_text("Take 3"),
            other.list.find_text("Take 3")
        );
    }

    #[test]
    fn the_current_row_has_the_mark_along_its_bottom() {
        let bar = (Rect::new(0, 60, 352, 4), dark().palette.accent_text);
        assert!(drawn(true).list.fills().any(|f| f == bar));
        assert!(!drawn(false).list.fills().any(|f| f == bar));
    }

    #[test]
    fn a_long_label_is_shortened_not_overflowed() {
        fits_at_every_scale(14.0, 4.0, |f, t, area| {
            row(LONG, true).draw(f, &M, t, area, State::FOCUSED);
        });
    }

    #[test]
    fn it_says_its_name_and_state_to_assistive_tech() {
        let f = drawn(true);
        let (name, role, state) = first_node(&f);
        assert_eq!(
            (name, role, state.current),
            ("Take 3", Role::ListItem, true)
        );
    }
}
