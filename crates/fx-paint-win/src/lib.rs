//! The Windows painter: Direct2D draws a [`fx_draw::DrawList`] and DirectWrite sets and measures
//! the letters. It paints on the app's own Direct3D 11 texture ([`Painter::new`]), on a window
//! ([`Painter::for_window`]) or off screen ([`Painter::offscreen`]).
//!
//! It is the only crate of the kit that talks to the system.
#![deny(missing_docs)]
#![deny(unsafe_op_in_unsafe_fn)]

#[cfg(any(test, feature = "testing"))]
pub mod testing;

#[cfg(all(windows, feature = "testing"))]
pub mod bench;
pub mod compare;

#[cfg(windows)]
mod device;
#[cfg(windows)]
mod painter;
#[cfg(windows)]
mod pen;
#[cfg(windows)]
mod png;
#[cfg(windows)]
mod system;
#[cfg(windows)]
mod text;

pub use compare::{compare, Diff};
#[cfg(windows)]
pub use painter::{Painted, Painter};
#[cfg(windows)]
pub use png::{load_png, save_png};
#[cfg(windows)]
pub use system::reduced_motion;
