//! A palette of one's own, checked for contrast the same way the kit checks its two.
//!
//! `cargo run -p fx-gallery --example custom_theme`

use fx_gallery::{palette_file, say};
use fx_ui::tokens::{contrast, Palette, DARK};

/// An amber accent over the dark theme. The same lines work with `fx-gallery --palette`.
const AMBER: &str = "
accent = 0xFFC247
accent_text = 0xFFC247
on_accent = 0x2A1A00
";

/// The pairs that carry text, with the least contrast each needs.
fn pairs(p: &Palette) -> [(&'static str, f64, f64); 4] {
    [
        ("text on panel", contrast(p.text, p.panel), 4.5),
        (
            "secondary text on panel",
            contrast(p.text_secondary, p.panel),
            4.5,
        ),
        (
            "accent text on panel",
            contrast(p.accent_text, p.panel),
            4.5,
        ),
        ("ink on the accent", contrast(p.on_accent, p.accent), 4.5),
    ]
}

fn main() -> Result<(), String> {
    let mut palette = DARK;
    palette_file::apply(&mut palette, AMBER)?;
    for (what, ratio, least) in pairs(&palette) {
        say::line(format_args!("{what}: {ratio:.1}:1 (needs {least}:1)"));
        if ratio < least {
            return Err(format!("{what} is hard to read"));
        }
    }
    Ok(())
}
