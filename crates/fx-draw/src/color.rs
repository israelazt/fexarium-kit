//! Colours.

/// A colour with alpha, in sRGB. Design tokens are opaque; alpha is for what is painted over
/// video or behind a dialog.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Default)]
pub struct Rgba {
    /// Red.
    pub r: u8,
    /// Green.
    pub g: u8,
    /// Blue.
    pub b: u8,
    /// Opacity: 255 is opaque.
    pub a: u8,
}

impl Rgba {
    /// An opaque colour from `0xRRGGBB`.
    pub const fn hex(value: u32) -> Self {
        Self {
            r: (value >> 16) as u8,
            g: (value >> 8) as u8,
            b: value as u8,
            a: 255,
        }
    }

    /// The same colour with another opacity.
    pub const fn with_alpha(self, a: u8) -> Self {
        Self { a, ..self }
    }

    /// `amount` of `self` (0.0 to 1.0) and the rest of `under`. It is how a "75 % opacity" is
    /// painted without any transparency.
    pub fn mix(self, under: Self, amount: f32) -> Self {
        let k = amount.clamp(0.0, 1.0);
        let m = |x: u8, y: u8| (f32::from(x) * k + f32::from(y) * (1.0 - k)).round() as u8;
        Self {
            r: m(self.r, under.r),
            g: m(self.g, under.g),
            b: m(self.b, under.b),
            a: m(self.a, under.a),
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn mixing_gives_the_colour_in_between_and_the_ends() {
        let (a, b) = (Rgba::hex(0x00C8_6400), Rgba::hex(0x0000_0064));
        assert_eq!(a.mix(b, 1.0), a);
        assert_eq!(a.mix(b, 0.0), b);
        assert_eq!(a.mix(b, 0.75), Rgba::hex(0x96_4B_19));
    }
}
