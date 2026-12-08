//! A value with its label in front and its figure behind (`design/system/components/Slider`).

use fx_draw::{AccessState, Frame, Measure, Rect, Role};
use fx_tokens::{scale, Theme, DATA};

use crate::common::run;
use crate::{focus_outline, State};

const TRACK_REM: f32 = 0.5;
const HANDLE_W_REM: f32 = 1.0;
const HANDLE_H_REM: f32 = 2.0;

/// A slider.
#[derive(Debug, Clone, Copy)]
pub struct Slider<'a, T> {
    /// What it changes, written in front.
    pub label: &'a str,
    /// From 0 to 1.
    pub value: f32,
    /// The value as the user reads it ("80 %").
    pub value_text: &'a str,
    /// The widest value text, so the track does not move when the figures change.
    pub widest: &'a str,
    /// What a press on the track means to the app.
    pub target: T,
}

/// The parts of a slider.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct SliderParts {
    /// The label.
    pub label: Rect,
    /// What can be pressed and dragged.
    pub reach: Rect,
    /// The line the value runs along; use it with [`value_at`].
    pub track: Rect,
    /// The figure.
    pub value: Rect,
}

/// The value (0 to 1) a pointer at `x` means on a track.
pub fn value_at(track: Rect, x: i32) -> f32 {
    ((x - track.x) as f32 / track.w.max(1) as f32).clamp(0.0, 1.0)
}

impl<T: Clone> Slider<'_, T> {
    /// Where everything goes.
    pub fn parts(&self, m: &dyn Measure, t: &Theme, area: Rect) -> SliderParts {
        let gap = t.px(scale::SPACE_1);
        let label_w = m.width(self.label, t.font(DATA)).min(area.w / 3);
        let value_w = m.width(self.widest, t.font(DATA.tabular())).min(area.w / 3);
        let (label, rest) = area.split_left(label_w);
        let (value, rest) = rest.split_right(value_w);
        let reach = rest.inset_x(gap);
        let half = t.rem(HANDLE_W_REM) / 2;
        let h = t.rem(TRACK_REM);
        let track = Rect::new(
            reach.x + half,
            reach.y + (reach.h - h) / 2,
            (reach.w - 2 * half).max(0),
            h,
        );
        SliderParts {
            label,
            reach,
            track,
            value,
        }
    }

    /// Draws it in `area`, normally `height_compact` tall.
    pub fn draw(&self, f: &mut Frame<T>, m: &dyn Measure, t: &Theme, area: Rect, state: State) {
        let state = state.effective();
        let parts = self.parts(m, t, area);
        let p = &t.palette;
        let value = self.value.clamp(0.0, 1.0);
        f.list
            .text(parts.label, self.label, run(t, DATA, p.text_secondary));
        f.list.text(
            parts.value,
            self.value_text,
            run(t, DATA.tabular(), p.text).end(),
        );
        let filled = if state.enabled {
            p.accent_text
        } else {
            p.text_secondary
        };
        let done = (parts.track.w as f32 * value).round() as i32;
        let (full, empty) = parts.track.split_left(done);
        f.list.fill(empty, p.panel2);
        f.list.fill(full, filled);
        let (w, h) = (t.rem(HANDLE_W_REM), t.rem(HANDLE_H_REM));
        let handle = Rect::new(full.right() - w / 2, area.y + (area.h - h) / 2, w, h);
        f.list.fill(handle, filled);
        if state.focused {
            focus_outline(&mut f.list, parts.reach, p.text, t);
        }
        if state.enabled {
            f.hit(parts.reach, self.target.clone());
        }
        let node = AccessState {
            disabled: !state.enabled,
            value: Some((value * 100.0).round() as i32),
            ..AccessState::default()
        };
        f.announce(parts.reach, Role::Slider, self.label, node);
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::testing::*;

    fn slider(value: f32, text: &str) -> Slider<'_, u32> {
        Slider {
            label: "Volume",
            value,
            value_text: text,
            widest: "100 %",
            target: 1,
        }
    }

    const AREA: Rect = Rect::new(0, 0, 400, 48);

    #[test]
    fn the_slider_value_does_not_move_when_its_figures_change() {
        let t = dark();
        let a = slider(0.01, "1 %").parts(&M, &t, AREA);
        let b = slider(1.0, "100 %").parts(&M, &t, AREA);
        assert_eq!(a, b);
    }

    #[test]
    fn the_track_is_half_a_rem_thick_and_centred() {
        let tr = slider(0.5, "50 %").parts(&M, &dark(), AREA).track;
        assert_eq!((tr.h, tr.y), (8, 20));
    }

    #[test]
    fn a_press_gives_the_value_under_the_pointer() {
        let track = Rect::new(100, 0, 200, 8);
        assert_eq!(value_at(track, 100), 0.0);
        assert_eq!(value_at(track, 200), 0.5);
        assert_eq!(value_at(track, 999), 1.0);
        assert_eq!(value_at(track, 0), 0.0);
    }

    #[test]
    fn it_fits_at_125_and_150_percent_without_cutting_text() {
        fits_at_every_scale(24.0, 3.0, |f, t, area| {
            slider(1.0, "100 %").draw(f, &M, t, area, State::FOCUSED);
        });
    }

    #[test]
    fn it_says_its_name_and_state_to_assistive_tech() {
        let f = frame(|f| slider(0.8, "80 %").draw(f, &M, &dark(), AREA, State::IDLE));
        let (name, role, state) = first_node(&f);
        assert_eq!(
            (name, role, state.value),
            ("Volume", Role::Slider, Some(80))
        );
    }
}
