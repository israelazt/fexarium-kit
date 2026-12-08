//! Adjoining options, one of them chosen (`design/system/components/SegmentedControl`). The
//! weight goes with the colour, so colour is never alone.

use fx_draw::{AccessState, Frame, Measure, Rect, Role, Weight};
use fx_tokens::{scale, Theme, BODY};

use crate::common::{run, Choice};
use crate::{focus_outline, motion};

/// Which option the pointer is over and which has the keyboard focus.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub struct Pointed {
    /// Under the pointer.
    pub hover: Option<usize>,
    /// With the focus.
    pub focus: Option<usize>,
}

/// A group of options.
#[derive(Debug, Clone, Copy)]
pub struct SegmentedControl<'a, T> {
    /// The name of the group for screen readers.
    pub name: &'a str,
    /// The options, left to right.
    pub options: &'a [Choice<'a, T>],
    /// The chosen one.
    pub selected: usize,
    /// Less air at the sides, for dense bars.
    pub dense: bool,
}

impl<T: Clone> SegmentedControl<'_, T> {
    fn option_width(&self, m: &dyn Measure, t: &Theme, label: &str) -> i32 {
        let side = if self.dense {
            scale::SPACE_1
        } else {
            scale::SPACE_2
        };
        // Measured in the chosen weight, so choosing does not move anything.
        let heavy = t.font(BODY.sized(BODY.size_px, Weight::ExtraBold));
        m.width(label, heavy) + 2 * t.px(side)
    }

    /// The width it takes when every option fits.
    pub fn width(&self, m: &dyn Measure, t: &Theme) -> i32 {
        self.options
            .iter()
            .map(|o| self.option_width(m, t, o.label))
            .sum()
    }

    /// Draws it from the left of `area`; if the options do not fit, they share the width.
    pub fn draw(&self, f: &mut Frame<T>, m: &dyn Measure, t: &Theme, area: Rect, on: Pointed) {
        let narrow = self.width(m, t) > area.w;
        let count = self.options.len().max(1) as i32;
        f.announce(area, Role::Group, self.name, AccessState::default());
        let mut x = area.x;
        for (i, option) in self.options.iter().enumerate() {
            let w = if narrow {
                area.w * (i as i32 + 1) / count - area.w * i as i32 / count
            } else {
                self.option_width(m, t, option.label)
            };
            let spot = Rect::new(x, area.y, w, area.h);
            x += w;
            self.option(f, t, spot, i, on);
        }
    }

    fn option(&self, f: &mut Frame<T>, t: &Theme, spot: Rect, i: usize, on: Pointed) {
        let option = &self.options[i];
        let chosen = i == self.selected;
        let p = &t.palette;
        let (back, ink, weight) = match (chosen, option.enabled) {
            (true, _) => (p.accent, p.on_accent, Weight::ExtraBold),
            (false, true) => (p.panel2, p.text, BODY.weight),
            (false, false) => (p.panel2, p.text_secondary, BODY.weight),
        };
        f.list.fill(spot, back);
        let hover = on.hover == Some(i) && !chosen && option.enabled;
        let style = BODY.sized(BODY.size_px, weight);
        let text = run(t, style, motion::small_hover(ink, back, hover)).center();
        f.list
            .text(spot.inset_x(t.px(scale::SPACE_0_5)), option.label, text);
        if on.focus == Some(i) {
            focus_outline(&mut f.list, spot, ink, t);
        }
        if option.enabled {
            f.hit(spot, option.target.clone());
        }
        let node = AccessState {
            pressed: chosen,
            disabled: !option.enabled,
            ..AccessState::default()
        };
        f.announce(spot, Role::Option, option.label, node);
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::testing::*;

    const OPTIONS: [Choice<'static, u32>; 3] = [
        Choice {
            label: "Soft",
            target: 1,
            enabled: true,
        },
        Choice {
            label: "Medium",
            target: 2,
            enabled: true,
        },
        Choice {
            label: "Hard",
            target: 3,
            enabled: true,
        },
    ];

    fn control(selected: usize) -> SegmentedControl<'static, u32> {
        SegmentedControl {
            name: "Noise",
            options: &OPTIONS,
            selected,
            dense: false,
        }
    }

    fn drawn(selected: usize, on: Pointed) -> Out {
        let area = Rect::new(0, 0, 600, 48);
        frame(|f| control(selected).draw(f, &M, &dark(), area, on))
    }

    #[test]
    fn the_options_touch_each_other() {
        let f = drawn(0, Pointed::default());
        let spots: Vec<Rect> = f.hits.iter().map(|h| h.area).collect();
        assert_eq!(spots[0].right(), spots[1].x);
        assert_eq!(spots[1].right(), spots[2].x);
        assert!(spots.iter().all(|s| s.h == 48));
    }

    #[test]
    fn the_chosen_option_is_bold_not_only_coloured() {
        let f = drawn(1, Pointed::default());
        let weights: Vec<Weight> = f.list.texts().map(|t| t.2.font.weight).collect();
        assert_eq!(weights[1], Weight::ExtraBold);
        assert_eq!(weights[0], Weight::SemiBold);
        assert!(f.list.uses(dark().palette.accent));
        let widths = |f: &Out| f.hits.iter().map(|h| h.area.w).collect::<Vec<_>>();
        assert_eq!(widths(&f), widths(&drawn(0, Pointed::default())));
    }

    #[test]
    fn focus_draws_an_inset_outline_in_the_text_colour() {
        let on = Pointed {
            focus: Some(1),
            ..Pointed::default()
        };
        let f = drawn(0, on);
        let ink = dark().palette.text;
        assert_eq!(f.list.fills().filter(|f| f.1 == ink).count(), 4);
    }

    #[test]
    fn long_labels_are_shortened_to_their_option() {
        fits_at_every_scale(8.0, 3.0, |f, t, area| {
            control(0).draw(f, &M, t, area, Pointed::default());
        });
    }

    #[test]
    fn it_says_its_name_and_state_to_assistive_tech() {
        let f = drawn(2, Pointed::default());
        assert_eq!(first_node(&f).1, Role::Group);
        assert_eq!(f.name_of(&f.access[0]), "Noise");
        assert!(f.access[3].state.pressed && !f.access[1].state.pressed);
    }
}
