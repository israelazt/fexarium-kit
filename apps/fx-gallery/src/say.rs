//! The only place of the gallery that writes to the console.

use std::fmt::Display;

/// A line of output.
pub fn line(text: impl Display) {
    println!("{text}");
}

/// A line about something that went wrong.
pub fn error(text: impl Display) {
    eprintln!("fx-gallery: {text}");
}
