//! The Arena style as data. Every value comes from `design/system/tokens.json`, through
//! `tools/tokens.py`: components read colours and sizes from here and hold none of their own.
#![forbid(unsafe_code)]
#![deny(missing_docs)]

#[rustfmt::skip]
mod generated;
pub mod guard;
pub mod motion;
mod palette;
pub mod scale;
mod theme;
mod type_scale;

pub use generated::{DARK, LIGHT, SCRIM_ALPHA};
pub use palette::{contrast, Palette, WHITE};
pub use scale::{px, rem};
pub use theme::{Mode, Theme};
pub use type_scale::{
    TextStyle, ACTION, BODY, BRAND, CODE, DATA, DISPLAY, ROW, TERMINAL, TITLE, TOAST,
};
