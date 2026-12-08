//! The bytes of the kit: fonts and the list of icons its components draw.
//!
//! The icon font itself is not here: each app cuts its own `lucide.ttf` with [`KIT_ICONS`] plus
//! its own icons (`tools/subset_fonts.py icons`).
#![forbid(unsafe_code)]
#![deny(missing_docs)]

pub mod icons;

pub use icons::KIT_ICONS;

/// Saira Condensed: Medium, SemiBold, Bold and ExtraBold, cut to Latin.
pub const SAIRA: [&[u8]; 4] = [
    include_bytes!("../assets/fonts/SairaCondensed-Medium.ttf"),
    include_bytes!("../assets/fonts/SairaCondensed-SemiBold.ttf"),
    include_bytes!("../assets/fonts/SairaCondensed-Bold.ttf"),
    include_bytes!("../assets/fonts/SairaCondensed-ExtraBold.ttf"),
];

/// Inter Regular, cut to Greek and Cyrillic.
#[cfg(feature = "extended-scripts")]
pub const INTER_REGULAR: &[u8] = include_bytes!("../assets/fonts/Inter-Regular.ttf");

/// Iosevka Charon Mono Regular, cut to Latin, arrows and box drawing.
#[cfg(feature = "mono")]
pub const IOSEVKA_REGULAR: &[u8] = include_bytes!("../assets/fonts/IosevkaCharonMono-Regular.ttf");

/// Every text font enabled by the features, for a painter to load.
pub fn text_fonts() -> impl Iterator<Item = &'static [u8]> {
    let fonts = SAIRA.into_iter();
    #[cfg(feature = "extended-scripts")]
    let fonts = fonts.chain([INTER_REGULAR]);
    #[cfg(feature = "mono")]
    let fonts = fonts.chain([IOSEVKA_REGULAR]);
    fonts
}

#[cfg(test)]
mod tests {
    use super::*;

    const LUCIDE: &[u8] = include_bytes!("../assets/fonts/full/lucide.ttf");

    fn u16_at(bytes: &[u8], at: usize) -> usize {
        usize::from(u16::from_be_bytes([bytes[at], bytes[at + 1]]))
    }

    fn u32_at(bytes: &[u8], at: usize) -> usize {
        (u16_at(bytes, at) << 16) | u16_at(bytes, at + 2)
    }

    /// Whether the font's character map (format 4 or 12) covers `code`.
    fn covers(font: &[u8], code: usize) -> bool {
        let tables = u16_at(font, 4);
        let cmap = (0..tables)
            .map(|i| 12 + i * 16)
            .find(|&at| &font[at..at + 4] == b"cmap")
            .map(|at| u32_at(font, at + 8))
            .expect("a cmap table");
        (0..u16_at(font, cmap + 2)).any(|i| {
            let sub = cmap + u32_at(font, cmap + 4 + i * 8 + 4);
            match u16_at(font, sub) {
                4 => {
                    let segments = u16_at(font, sub + 6) / 2;
                    (0..segments).any(|s| {
                        let end = u16_at(font, sub + 14 + 2 * s);
                        let start = u16_at(font, sub + 16 + 2 * segments + 2 * s);
                        code >= start && code <= end && end != 0xFFFF
                    })
                }
                12 => (0..u32_at(font, sub + 12)).any(|g| {
                    let at = sub + 16 + g * 12;
                    code >= u32_at(font, at) && code <= u32_at(font, at + 4)
                }),
                _ => false,
            }
        })
    }

    #[test]
    fn every_kit_icon_is_in_lucide() {
        for (name, glyph) in KIT_ICONS {
            assert!(covers(LUCIDE, *glyph as usize), "{name} is not in Lucide");
        }
        assert!(!covers(LUCIDE, 'A' as usize), "the check can say no");
    }

    #[test]
    fn each_optional_font_comes_only_with_its_feature() {
        let extra =
            usize::from(cfg!(feature = "extended-scripts")) + usize::from(cfg!(feature = "mono"));
        assert_eq!(text_fonts().count(), 4 + extra);
    }
}
