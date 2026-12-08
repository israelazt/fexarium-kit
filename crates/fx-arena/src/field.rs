//! Text input and search (`design/system/components/Field`). The kit does not edit text: the app
//! gives the value and where the caret is.

use fx_assets::icons;
use fx_draw::{AccessState, DrawList, Frame, Measure, Rect, Role};
use fx_tokens::{scale, Theme, BODY, DATA};

use crate::common::run;
use crate::{focus_outline, State};

/// A text field.
#[derive(Debug, Clone, Copy)]
pub struct Field<'a, T> {
    /// The visible label above, if any.
    pub label: Option<&'a str>,
    /// Its name for screen readers.
    pub name: &'a str,
    /// What was typed.
    pub value: &'a str,
    /// Shown while nothing was typed.
    pub placeholder: &'a str,
    /// Puts the search icon in front.
    pub search: bool,
    /// The byte of `value` the caret is before; `None` hides it.
    pub caret: Option<usize>,
    /// What a press means to the app.
    pub target: T,
}

/// The label above a box, and the box. Shared with the select.
pub(crate) fn labelled(list: &mut DrawList, t: &Theme, area: Rect, label: Option<&str>) -> Rect {
    let Some(label) = label else {
        return area;
    };
    let (top, rest) = area.split_top(area.h - t.px(scale::HEIGHT_COMPACT));
    list.text(top, label, run(t, DATA, t.palette.text_secondary));
    rest
}

/// The box of a field or a select: `panel` with a 2 px border. Returns what is inside.
pub(crate) fn boxed(list: &mut DrawList, t: &Theme, area: Rect) -> Rect {
    list.fill(area, t.palette.panel);
    list.outline(area, t.px(scale::STROKE_FIELD), t.palette.border);
    area.inset_x(t.px(scale::SPACE_1))
}

/// The height of a box with or without its label.
pub(crate) fn labelled_height(t: &Theme, labelled: bool) -> i32 {
    let box_height = t.px(scale::HEIGHT_COMPACT);
    if labelled {
        box_height + DATA.line_height(t.scale) + t.px(scale::SPACE_0_35)
    } else {
        box_height
    }
}

impl<T: Clone> Field<'_, T> {
    /// The height it needs.
    pub fn height(&self, t: &Theme) -> i32 {
        labelled_height(t, self.label.is_some())
    }

    /// Draws it in `area`, [`height`](Self::height) tall.
    pub fn draw(&self, f: &mut Frame<T>, m: &dyn Measure, t: &Theme, area: Rect, state: State) {
        let state = state.effective();
        let outer = labelled(&mut f.list, t, area, self.label);
        let mut inner = boxed(&mut f.list, t, outer);
        let p = &t.palette;
        if self.search {
            let side = t.px(scale::ICON_SMALL);
            let (icon, rest) = inner.split_left(side);
            f.list.icon(
                icon,
                icons::SEARCH,
                t.icon(scale::ICON_SMALL),
                p.text_secondary,
            );
            inner = rest.split_left(t.px(scale::SPACE_0_5)).1;
        }
        let (text, color) = if self.value.is_empty() {
            (self.placeholder, p.text_secondary)
        } else {
            (self.value, p.text)
        };
        f.list.text(inner, text, run(t, BODY, color));
        if let Some(before) = self.caret.and_then(|at| self.value.get(..at)) {
            let x = inner.x + m.width(before, t.font(BODY)).min(inner.w);
            let h = t.rem(1.5);
            let caret = Rect::new(x, outer.y + (outer.h - h) / 2, t.px(scale::STROKE_FIELD), h);
            f.list.fill(caret, p.text);
        }
        if state.focused {
            focus_outline(&mut f.list, outer, p.text, t);
        }
        if state.enabled {
            f.hit(outer, self.target.clone());
        }
        let node = AccessState {
            disabled: !state.enabled,
            ..AccessState::default()
        };
        f.announce(outer, Role::TextField, self.name, node);
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::testing::*;

    fn field(value: &str) -> Field<'_, u32> {
        Field {
            label: Some("Name"),
            name: "Take name",
            value,
            placeholder: "Search takes",
            search: true,
            caret: Some(value.len()),
            target: 1,
        }
    }

    fn drawn(value: &str, state: State) -> Out {
        let t = dark();
        let area = Rect::new(0, 0, 320, field(value).height(&t));
        frame(|f| field(value).draw(f, &M, &t, area, state))
    }

    #[test]
    fn the_placeholder_shows_only_while_empty() {
        assert!(drawn("", State::IDLE)
            .list
            .find_text("Search takes")
            .is_some());
        let f = drawn("abc", State::IDLE);
        assert!(f.list.find_text("abc").is_some());
        assert!(f.list.find_text("Search takes").is_none());
    }

    #[test]
    fn the_box_has_a_border_of_two_pixels() {
        let border = dark().palette.border;
        let f = drawn("", State::IDLE);
        let sides: Vec<Rect> = f
            .list
            .fills()
            .filter(|f| f.1 == border)
            .map(|f| f.0)
            .collect();
        assert_eq!(sides.len(), 4);
        assert_eq!(sides[0].h, 2);
    }

    #[test]
    fn focus_draws_an_inset_outline_in_the_text_colour() {
        let ink = dark().palette.text;
        let f = drawn("", State::FOCUSED);
        // Four sides of the outline and the caret.
        assert_eq!(f.list.fills().filter(|f| f.1 == ink).count(), 5);
    }

    #[test]
    fn a_long_label_is_shortened_not_overflowed() {
        fits_at_every_scale(14.0, 5.0, |f, t, area| {
            field(LONG).draw(f, &M, t, area, State::IDLE);
        });
    }

    #[test]
    fn it_says_its_name_and_state_to_assistive_tech() {
        let f = drawn("", State::IDLE);
        let (name, role, _) = first_node(&f);
        assert_eq!((name, role), ("Take name", Role::TextField));
    }
}
