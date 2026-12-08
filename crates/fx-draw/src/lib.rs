//! The draw contract of Fexarium Kit: what an interface asks to have painted, in physical pixels
//! from the top left of the window.
//!
//! An interface fills a [`Frame`] (a [`DrawList`], clickable [`Hit`]s and accessibility nodes) and
//! a painter turns the list into pixels. Nothing here knows a colour scheme, an app or a system.
#![forbid(unsafe_code)]
#![deny(missing_docs)]

mod color;
mod draw;
mod frame;
mod geometry;
mod hit;
pub mod text;

#[cfg(any(test, feature = "testing"))]
pub mod testing;

pub use color::Rgba;
pub use draw::{
    Align, Draw, DrawList, Family, Floating, Font, Lines, Span, TextRun, VAlign, Weight,
};
pub use frame::{Access, AccessState, Frame, Role};
pub use geometry::Rect;
pub use hit::{hit_at, Hit};
pub use text::{Measure, Metrics};
