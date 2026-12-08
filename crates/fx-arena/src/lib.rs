//! The components of the Arena design system: straight rectangles, no shadows, a 4 px bar on
//! whatever is active.
//!
//! Each component is a small struct with the data it shows, already translated, and a `draw`
//! method that writes into a [`Frame`](fx_draw::Frame): what to paint, what can be pressed (with
//! the caller's own target) and what to tell assistive technology. None of them keeps state or
//! decides what a press does. The guides are in `design/system/components/`.
#![forbid(unsafe_code)]
#![deny(missing_docs)]

pub mod autohide;
mod badge;
mod card;
mod common;
mod fault_banner;
mod field;
pub mod focus;
mod icon_button;
mod list_row;
pub mod logo;
mod meter;
pub mod motion;
mod primary_action;
mod progress;
mod secondary_button;
mod section_title;
mod segmented_control;
mod select;
mod slider;
mod state;
mod status_dot;
mod switch;
mod toast;
pub mod two_lines;

pub use badge::{Badge, BadgeKind};
pub use card::Card;
pub use common::{active_bar, label, text_width, Choice};
pub use fault_banner::FaultBanner;
pub use field::Field;
pub use focus::{focus_outline, FocusKey, FocusRing};
pub use icon_button::{IconButton, IconKind, WindowButton};
pub use list_row::ListRow;
pub use logo::{Logo, LogoArt, LogoInk};
pub use meter::Meter;
pub use primary_action::{ActionIcon, PrimaryAction};
pub use progress::{Progress, Queue};
pub use secondary_button::{ButtonSize, SecondaryButton};
pub use section_title::SectionTitle;
pub use segmented_control::{Pointed, SegmentedControl};
pub use select::Select;
pub use slider::{value_at, Slider, SliderParts};
pub use state::State;
pub use status_dot::{SourceState, StatusDot};
pub use switch::Switch;
pub use toast::Toast;

#[cfg(test)]
mod testing;
