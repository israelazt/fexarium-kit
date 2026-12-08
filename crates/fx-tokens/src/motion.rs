//! How things move. With reduced motion everything is immediate.

use crate::Theme;

/// Showing or hiding panels and controls.
pub const PANEL_MS: u32 = 220;
/// A big button rising under the pointer.
pub const HOVER_MS: u32 = 120;
/// How far a big button rises, in logical pixels.
pub const LIFT_PX: f32 = 4.0;
/// What is left of a small control's own colour under the pointer.
pub const SMALL_HOVER_OPACITY: f32 = 0.75;
/// The easing curve, as the two control points of a CSS `cubic-bezier`.
pub const CURVE: (f32, f32, f32, f32) = (0.2, 0.9, 0.2, 1.0);
/// How long a toast stays.
pub const TOAST_MS: u32 = 2200;
/// How long it stays while gaming.
pub const TOAST_GAMING_MS: u32 = 2600;
/// How often an animation asks to be painted again.
pub const FRAME_MS: u64 = 16;

/// The duration of an animation under a theme: 0 with reduced motion.
pub fn duration(ms: u32, theme: &Theme) -> u32 {
    if theme.reduced_motion {
        0
    } else {
        ms
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn with_reduced_motion_everything_lasts_nothing() {
        let mut theme = Theme::dark(1.0);
        assert_eq!(duration(PANEL_MS, &theme), 220);
        theme.reduced_motion = true;
        for ms in [PANEL_MS, HOVER_MS] {
            assert_eq!(duration(ms, &theme), 0);
        }
    }
}
