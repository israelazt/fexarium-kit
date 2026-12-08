//! The window frame of a Fexarium Kit app.
//!
//! [`frame`] cuts the window into the slots an app paints into, with the background showing
//! between the pieces. [`Header`], [`StatusBar`], [`SidePanel`] and [`ActionFooter`] fill them,
//! and [`hit_zone`] says what a point of the window is for dragging and resizing.
#![forbid(unsafe_code)]
#![deny(missing_docs)]

mod action_footer;
mod frame;
mod header;
mod side_panel;
mod status_bar;
mod zones;

pub use action_footer::ActionFooter;
pub use frame::{frame, Parts, ShellSlots, SideWidth};
pub use header::{Header, HeaderPart, Links, WindowButtons};
pub use side_panel::{side_width, SidePanel};
pub use status_bar::{Notice, StatusBar};
pub use zones::{hit_zone, Edge, Zone};
