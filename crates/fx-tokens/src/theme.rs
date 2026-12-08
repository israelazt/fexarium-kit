//! What a view is drawn with: palette, screen scale and the user's motion preference.

use crate::{Palette, TextStyle, DARK, LIGHT};
use fx_draw::Font;

/// Which of the two themes the palette is based on.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub enum Mode {
    /// The main one.
    #[default]
    Dark,
    /// The light one.
    Light,
}

/// Everything about the look that components need.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Theme {
    /// Dark or light.
    pub mode: Mode,
    /// The colours.
    pub palette: Palette,
    /// The screen scale: 1.0 at 100 % Windows scaling.
    pub scale: f32,
    /// The user asked Windows for no animations.
    pub reduced_motion: bool,
}

impl Theme {
    /// The dark theme at a screen scale.
    pub const fn dark(scale: f32) -> Self {
        Self {
            mode: Mode::Dark,
            palette: DARK,
            scale,
            reduced_motion: false,
        }
    }

    /// The light theme at a screen scale.
    pub const fn light(scale: f32) -> Self {
        Self {
            mode: Mode::Light,
            palette: LIGHT,
            scale,
            reduced_motion: false,
        }
    }

    /// Rem to physical pixels.
    pub fn rem(&self, amount: f32) -> i32 {
        crate::rem(amount, self.scale)
    }

    /// Logical pixels (a token) to physical, never below 1.
    pub fn px(&self, logical: f32) -> i32 {
        crate::px(logical, self.scale)
    }

    /// A text style at this scale.
    pub fn font(&self, style: TextStyle) -> Font {
        style.font(self.scale)
    }

    /// An icon size at this scale.
    pub fn icon(&self, logical: f32) -> u16 {
        u16::try_from(self.px(logical)).unwrap_or(u16::MAX)
    }
}
