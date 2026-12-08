//! A button with two states that says which in words (`design/system/components/Switch`).

use fx_draw::{AccessState, Frame, Measure, Rect, Role, Weight};
use fx_tokens::{scale, Theme, BODY};

use crate::common::run;
use crate::{focus_outline, motion, State};

/// The width of a switch in rem, so it does not jump when the label changes.
const WIDTH_REM: f32 = 10.0;

/// A two-state button.
#[derive(Debug, Clone, Copy)]
pub struct Switch<'a, T> {
    /// What it switches, for screen readers.
    pub name: &'a str,
    /// The word for the current state ("On", "Not recorded").
    pub label: &'a str,
    /// Whether it is on.
    pub on: bool,
    /// Being recorded: shown in `rec` and it cannot be changed.
    pub recording: bool,
    /// What a press means to the app.
    pub target: T,
}

impl<T: Clone> Switch<'_, T> {
    /// Its default size: `(width, height)`.
    pub fn size(t: &Theme) -> (i32, i32) {
        (t.rem(WIDTH_REM), t.px(scale::HEIGHT_COMPACT))
    }

    /// Draws it in `area`.
    pub fn draw(&self, f: &mut Frame<T>, _m: &dyn Measure, t: &Theme, area: Rect, state: State) {
        let mut state = state.effective();
        if self.recording {
            state = State::DISABLED;
        }
        let p = &t.palette;
        let (back, ink, weight) = if self.recording {
            (p.rec, fx_tokens::WHITE, Weight::ExtraBold)
        } else if !state.enabled {
            (p.panel2, p.text_secondary, BODY.weight)
        } else if self.on {
            (p.accent, p.on_accent, Weight::ExtraBold)
        } else {
            (p.panel2, p.text, BODY.weight)
        };
        f.list.fill(area, back);
        let style = BODY.sized(BODY.size_px, weight);
        let shown = motion::small_hover(ink, back, state.hover);
        let text = run(t, style, shown).center();
        f.list
            .text(area.inset_x(t.px(scale::SPACE_0_5)), self.label, text);
        if state.focused {
            focus_outline(&mut f.list, area, ink, t);
        }
        if state.enabled {
            f.hit(area, self.target.clone());
        }
        let node = AccessState {
            pressed: self.on || self.recording,
            disabled: !state.enabled,
            ..AccessState::default()
        };
        f.announce(area, Role::Toggle, self.name, node);
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::testing::*;

    fn switch(label: &str, on: bool, recording: bool) -> Switch<'_, u32> {
        Switch {
            name: "Microphone",
            label,
            on,
            recording,
            target: 1,
        }
    }

    fn drawn(on: bool, recording: bool, state: State) -> Out {
        let area = Rect::new(0, 0, 160, 48);
        frame(|f| switch("Yes", on, recording).draw(f, &M, &dark(), area, state))
    }

    #[test]
    fn on_is_the_accent_and_off_the_second_panel() {
        let p = dark().palette;
        assert!(drawn(true, false, State::IDLE).list.uses(p.accent));
        let off = drawn(false, false, State::IDLE);
        assert!(off.list.uses(p.panel2) && !off.list.uses(p.accent));
    }

    #[test]
    fn a_disabled_switch_is_dim_in_either_position() {
        let p = dark().palette;
        let f = drawn(true, false, State::DISABLED);
        assert!(f.list.uses(p.text_secondary) && !f.list.uses(p.accent));
    }

    #[test]
    fn while_recording_it_cannot_be_changed() {
        let f = drawn(true, true, State::IDLE);
        assert!(f.list.uses(dark().palette.rec));
        assert!(f.hits.is_empty());
    }

    #[test]
    fn the_switch_keeps_its_width_when_its_label_changes() {
        let t = dark();
        assert_eq!(Switch::<u32>::size(&t), (160, 48));
    }

    #[test]
    fn a_long_label_is_shortened_not_overflowed() {
        fits_at_every_scale(10.0, 3.0, |f, t, area| {
            switch(LONG, true, false).draw(f, &M, t, area, State::FOCUSED);
        });
    }

    #[test]
    fn it_says_its_name_and_state_to_assistive_tech() {
        let f = drawn(true, false, State::IDLE);
        let (name, role, state) = first_node(&f);
        assert_eq!(
            (name, role, state.pressed),
            ("Microphone", Role::Toggle, true)
        );
    }
}
