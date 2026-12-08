//! The two movements of the style: the curve, and what the pointer does to a control.

use std::time::Duration;

use fx_draw::{Frame, Rgba};
use fx_tokens::{motion, Theme};

use crate::State;

/// A CSS `cubic-bezier(x1, y1, x2, y2)`: the progress at the moment `x`, both from 0 to 1.
pub fn cubic_bezier((x1, y1, x2, y2): (f32, f32, f32, f32), x: f32) -> f32 {
    let x = x.clamp(0.0, 1.0);
    let at = |a: f32, b: f32, t: f32| {
        let u = 1.0 - t;
        3.0 * u * u * t * a + 3.0 * u * t * t * b + t * t * t
    };
    // x(t) grows with t, so halving finds the t of this x.
    let (mut low, mut high) = (0.0_f32, 1.0_f32);
    for _ in 0..24 {
        let mid = (low + high) / 2.0;
        if at(x1, x2, mid) < x {
            low = mid;
        } else {
            high = mid;
        }
    }
    at(y1, y2, (low + high) / 2.0)
}

/// The curve of the design system.
pub fn ease(x: f32) -> f32 {
    cubic_bezier(motion::CURVE, x)
}

/// How far up (a negative number of pixels) a big button is drawn: 4 px in 120 ms under the
/// pointer, back when pressed, and not at all with reduced motion. Asks `frame` to be painted
/// again while it moves.
pub fn lift<T>(frame: &mut Frame<T>, t: &Theme, state: State) -> i32 {
    if !state.hover || state.pressed || !state.enabled || t.reduced_motion {
        return 0;
    }
    let progress = (state.hover_ms as f32 / motion::HOVER_MS as f32).min(1.0);
    if progress < 1.0 {
        frame.wake_at_earliest(Duration::from_millis(motion::FRAME_MS));
    }
    -((t.px(motion::LIFT_PX) as f32 * ease(progress)).round() as i32)
}

/// The colour of a small control under the pointer: 75 % of its own and the rest of what is
/// under it, so nothing is transparent.
pub fn small_hover(color: Rgba, under: Rgba, hover: bool) -> Rgba {
    if hover {
        color.mix(under, motion::SMALL_HOVER_OPACITY)
    } else {
        color
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_curve_starts_fast_and_ends_at_one() {
        assert!(ease(0.0).abs() < 1e-3);
        assert!((ease(1.0) - 1.0).abs() < 1e-3);
        assert!((ease(0.5) - 0.9626).abs() < 2e-3, "{}", ease(0.5));
    }

    #[test]
    fn a_big_button_rises_four_pixels_with_the_pointer_and_not_without() {
        let t = Theme::dark(1.0);
        let mut f: Frame<()> = Frame::default();
        assert_eq!(lift(&mut f, &t, State::HOVER), -4);
        assert_eq!(lift(&mut f, &t, State::IDLE), 0);
        assert_eq!(f.next_wake, None, "at rest nothing asks to be painted");
        let starting = State {
            hover_ms: 30,
            ..State::HOVER
        };
        assert!((-4..0).contains(&lift(&mut f, &t, starting)));
        assert!(f.next_wake.is_some());
    }

    #[test]
    fn with_reduced_motion_nothing_rises() {
        let mut t = Theme::dark(1.0);
        t.reduced_motion = true;
        assert_eq!(lift(&mut Frame::<()>::default(), &t, State::HOVER), 0);
    }
}
