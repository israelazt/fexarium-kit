//! The scale: 1rem is 16 logical pixels, and everything is multiplied by the screen scale.

pub use crate::generated::{
    HEIGHT_COMPACT, HEIGHT_MEDIUM, HEIGHT_PRIMARY, HEIGHT_STATUS, SPACE_0_35, SPACE_0_5, SPACE_1,
    SPACE_2, SPACE_3, SPACE_4, SPACE_6, SPACE_8, STROKE_FIELD, STROKE_FRAME, STROKE_MARK,
    STROKE_SEPARATOR, WINDOW_BUTTON_WIDTH,
};

/// Logical pixels in a rem.
pub const REM_PX: f32 = 16.0;
/// Icons in icon-only buttons, dense rows and badges.
pub const ICON_SMALL: f32 = 16.0;
/// Icons inside buttons with text.
pub const ICON: f32 = 24.0;
/// Icons in 6rem actions.
pub const ICON_LARGE: f32 = 32.0;

/// Rem to physical pixels.
pub fn rem(amount: f32, scale: f32) -> i32 {
    (amount * REM_PX * scale).round() as i32
}

/// Logical pixels to physical, never below 1.
pub fn px(logical: f32, scale: f32) -> i32 {
    (logical * scale).round().max(1.0) as i32
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn rem_and_px_follow_the_screen_scale() {
        for (scale, three_rem, mark, line) in [
            (1.0, 48, 4, 1),
            (1.25, 60, 5, 1),
            (1.5, 72, 6, 2),
            (2.0, 96, 8, 2),
        ] {
            assert_eq!(rem(3.0, scale), three_rem);
            assert_eq!(px(STROKE_MARK, scale), mark);
            assert_eq!(px(STROKE_SEPARATOR, scale), line);
        }
        assert_eq!(px(0.2, 1.0), 1, "never nothing");
        assert_eq!(HEIGHT_COMPACT, 48.0);
        assert_eq!(WINDOW_BUTTON_WIDTH, 46.0);
    }
}
