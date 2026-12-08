//! Greek and Cyrillic come from the bundled Inter; everything else the interface font lacks, from
//! the system's own fallback.

use windows::core::HSTRING;
use windows::Win32::Graphics::DirectWrite::{
    IDWriteFactory5, IDWriteFontCollection, IDWriteFontFallback, DWRITE_UNICODE_RANGE,
};

use super::failed;

const RANGES: [DWRITE_UNICODE_RANGE; 2] = [
    // Greek and Coptic.
    DWRITE_UNICODE_RANGE {
        first: 0x0370,
        last: 0x03FF,
    },
    // Cyrillic.
    DWRITE_UNICODE_RANGE {
        first: 0x0400,
        last: 0x04FF,
    },
];

pub fn inter(
    factory: &IDWriteFactory5,
    own: &IDWriteFontCollection,
) -> Result<IDWriteFontFallback, String> {
    // SAFETY: a plain call on a live factory.
    let builder = unsafe { factory.CreateFontFallbackBuilder() }
        .map_err(failed("CreateFontFallbackBuilder"))?;
    let family = HSTRING::from("Inter");
    // SAFETY: the ranges, the name and the collection live through the calls.
    unsafe {
        builder
            .AddMapping(&RANGES, &[family.as_ptr()], own, None, None, 1.0)
            .map_err(failed("AddMapping"))?;
        let system = factory
            .GetSystemFontFallback()
            .map_err(failed("GetSystemFontFallback"))?;
        builder
            .AddMappings(&system)
            .map_err(failed("AddMappings"))?;
        builder
            .CreateFontFallback()
            .map_err(failed("CreateFontFallback"))
    }
}
