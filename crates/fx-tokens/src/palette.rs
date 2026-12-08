//! The colours. [`DARK`](crate::DARK) and [`LIGHT`](crate::LIGHT) are the defaults; an app may
//! build its own palette with the same fields.

use fx_draw::Rgba;

macro_rules! palette {
    ($($(#[$doc:meta])* $name:ident,)*) => {
        /// One field per colour token of the design system, all opaque.
        #[derive(Debug, Clone, Copy, PartialEq, Eq)]
        pub struct Palette {
            $($(#[$doc])* pub $name: Rgba,)*
        }

        impl Palette {
            /// Every colour with its token name, in the order of the design system.
            pub fn named(&self) -> [(&'static str, Rgba); 26] {
                [$((stringify!($name), self.$name),)*]
            }

            /// Changes a colour by its token name; `false` if there is none.
            pub fn set(&mut self, token: &str, value: Rgba) -> bool {
                match token {
                    $(stringify!($name) => self.$name = value,)*
                    _ => return false,
                }
                true
            }
        }
    };
}

palette! {
    /// Window background; shows between pieces.
    background,
    /// Header, cards, footers, side panels and status bar.
    panel,
    /// Unselected options, unlit segments and the current row.
    panel2,
    /// 1 px separators and badge borders.
    line,
    /// Main text.
    text,
    /// Subtitles and secondary data.
    text_secondary,
    /// The 4 px bar, accent-coloured text and sliders.
    accent_text,
    /// Border of fields and selects.
    border,
    /// Warning text.
    warning_text,
    /// Background of warning bands.
    band,
    /// Error text.
    error,
    /// Background of error notices.
    error_background,
    /// Background of added lines in a diff.
    added_background,
    /// Fill of the primary action and the selected option.
    accent,
    /// Text and icons on `accent`.
    on_accent,
    /// Background of whatever is recording.
    rec,
    /// Record icon at rest and the red zone of the meter.
    rec_dot,
    /// Background of the close button under the pointer.
    close_hover,
    /// Background of the fault banner and the orange zone of the meter.
    fault,
    /// Text on `fault`.
    on_fault,
    /// Source ready.
    ready_dot,
    /// Source disconnected.
    disconnected_dot,
    /// Behind video and captured images.
    behind_video,
    /// Letterform of the logos.
    logo,
    /// Background of the app icon.
    icon_tile,
    /// Dims what is behind a dialog; paint it with [`SCRIM_ALPHA`](crate::SCRIM_ALPHA).
    scrim,
}

/// The white the guides ask for on `rec` and `close_hover`, in both themes.
pub const WHITE: Rgba = Rgba::hex(0xFF_FF_FF);

/// The WCAG contrast ratio of two opaque colours, from 1 to 21.
pub fn contrast(a: Rgba, b: Rgba) -> f64 {
    let luminance = |color: Rgba| {
        let channel = |c: u8| {
            let s = f64::from(c) / 255.0;
            if s <= 0.039_28 {
                s / 12.92
            } else {
                ((s + 0.055) / 1.055).powf(2.4)
            }
        };
        0.2126 * channel(color.r) + 0.7152 * channel(color.g) + 0.0722 * channel(color.b)
    };
    let (a, b) = (luminance(a), luminance(b));
    (a.max(b) + 0.05) / (a.min(b) + 0.05)
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::{DARK, LIGHT};

    fn readable(theme: &str, pairs: &[(&str, Rgba, Rgba)]) {
        for (name, fg, bg) in pairs {
            let ratio = contrast(*fg, *bg);
            assert!(ratio >= 4.5, "{theme} {name}: {ratio:.2}:1");
        }
    }

    #[test]
    fn the_text_is_readable_on_every_background_in_both_themes() {
        for (theme, p) in [("dark", DARK), ("light", LIGHT)] {
            readable(
                theme,
                &[
                    ("text/background", p.text, p.background),
                    ("text/panel", p.text, p.panel),
                    ("text/panel2", p.text, p.panel2),
                    ("secondary/background", p.text_secondary, p.background),
                    ("secondary/panel", p.text_secondary, p.panel),
                    ("secondary/panel2", p.text_secondary, p.panel2),
                ],
            );
        }
    }

    #[test]
    fn the_accent_and_the_alerts_are_readable_as_text() {
        for (theme, p) in [("dark", DARK), ("light", LIGHT)] {
            readable(
                theme,
                &[
                    ("accent_text/panel", p.accent_text, p.panel),
                    ("warning_text/panel", p.warning_text, p.panel),
                    ("error/panel", p.error, p.panel),
                    ("warning_text/band", p.warning_text, p.band),
                ],
            );
        }
    }

    #[test]
    fn the_text_on_fills_is_readable() {
        for (theme, p) in [("dark", DARK), ("light", LIGHT)] {
            readable(
                theme,
                &[
                    ("on_accent/accent", p.on_accent, p.accent),
                    ("on_fault/fault", p.on_fault, p.fault),
                    ("white/rec", WHITE, p.rec),
                    ("panel/text (toast)", p.panel, p.text),
                ],
            );
        }
    }

    #[test]
    fn every_token_is_opaque() {
        for p in [DARK, LIGHT] {
            assert!(p.named().iter().all(|(_, c)| c.a == 255));
        }
    }

    #[test]
    fn the_shared_tokens_are_the_same_in_both_themes() {
        let shared = [
            "accent",
            "on_accent",
            "rec",
            "rec_dot",
            "close_hover",
            "fault",
            "on_fault",
            "ready_dot",
            "disconnected_dot",
            "behind_video",
            "icon_tile",
            "scrim",
        ];
        for ((name, dark), (_, light)) in DARK.named().into_iter().zip(LIGHT.named()) {
            assert_eq!(shared.contains(&name), dark == light, "{name}");
        }
    }

    #[test]
    fn a_palette_can_be_changed_by_token_name() {
        let mut mine = DARK;
        assert!(mine.set("accent", WHITE));
        assert!(!mine.set("nope", WHITE));
        assert_eq!(mine.accent, WHITE);
    }
}
