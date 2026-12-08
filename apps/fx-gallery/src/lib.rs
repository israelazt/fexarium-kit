//! The pages of the gallery, shared by the window, the screenshots, the tests and the benches.
#![forbid(unsafe_code)]

pub mod pages;
pub mod palette_file;
pub mod say;
pub mod shot;

/// The cut Lucide font with the icons the gallery draws.
pub const ICONS: &[u8] = include_bytes!("../assets/lucide.ttf");
