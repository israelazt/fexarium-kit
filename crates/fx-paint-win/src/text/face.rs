//! What a font file says about itself: vertical metrics and the widths of the figures.

use windows::core::{BOOL, HSTRING};
use windows::Win32::Graphics::DirectWrite::{
    IDWriteFontCollection, IDWriteFontFace, DWRITE_FONT_METRICS, DWRITE_FONT_STRETCH,
    DWRITE_FONT_STYLE_NORMAL, DWRITE_FONT_WEIGHT, DWRITE_GLYPH_METRICS,
};

use super::failed;

/// In design units of the font.
#[derive(Debug, Clone, Copy)]
pub struct Design {
    pub per_em: f32,
    pub ascent: f32,
    pub descent: f32,
    pub cap_height: f32,
    /// The advance of each figure, 0 to 9.
    pub figures: [f32; 10],
}

fn face(
    collection: &IDWriteFontCollection,
    family: &str,
    weight: DWRITE_FONT_WEIGHT,
    stretch: DWRITE_FONT_STRETCH,
) -> Result<IDWriteFontFace, String> {
    let (mut index, mut exists) = (0_u32, BOOL(0));
    // SAFETY: a live collection, a string that lives through the call and two places to write.
    unsafe { collection.FindFamilyName(&HSTRING::from(family), &mut index, &mut exists) }
        .map_err(failed("FindFamilyName"))?;
    if !exists.as_bool() {
        return Err(format!("no font family {family}"));
    }
    // SAFETY: the index was just returned by the collection.
    let family = unsafe { collection.GetFontFamily(index) }.map_err(failed("GetFontFamily"))?;
    // SAFETY: a live family and plain values.
    let font = unsafe { family.GetFirstMatchingFont(weight, stretch, DWRITE_FONT_STYLE_NORMAL) }
        .map_err(failed("GetFirstMatchingFont"))?;
    // SAFETY: a live font.
    unsafe { font.CreateFontFace() }.map_err(failed("CreateFontFace"))
}

pub fn design(
    collection: &IDWriteFontCollection,
    family: &str,
    weight: DWRITE_FONT_WEIGHT,
    stretch: DWRITE_FONT_STRETCH,
) -> Result<Design, String> {
    let face = face(collection, family, weight, stretch)?;
    let mut metrics = DWRITE_FONT_METRICS::default();
    // SAFETY: a live face and a place for the metrics.
    unsafe { face.GetMetrics(&mut metrics) };
    let codes: [u32; 10] = std::array::from_fn(|i| u32::from('0') + i as u32);
    let mut glyphs = [0_u16; 10];
    // SAFETY: both arrays hold the ten elements the count says.
    unsafe { face.GetGlyphIndices(codes.as_ptr(), 10, glyphs.as_mut_ptr()) }
        .map_err(failed("GetGlyphIndices"))?;
    let mut figures = [DWRITE_GLYPH_METRICS::default(); 10];
    // SAFETY: both arrays hold the ten elements the count says.
    unsafe { face.GetDesignGlyphMetrics(glyphs.as_ptr(), 10, figures.as_mut_ptr(), false) }
        .map_err(failed("GetDesignGlyphMetrics"))?;
    Ok(Design {
        per_em: f32::from(metrics.designUnitsPerEm.max(1)),
        ascent: f32::from(metrics.ascent),
        descent: f32::from(metrics.descent),
        cap_height: f32::from(metrics.capHeight),
        figures: figures.map(|g| g.advanceWidth as f32),
    })
}
