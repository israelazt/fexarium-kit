//! Writing and reading PNG files with the system's imaging component.

use std::path::Path;

use windows::core::HSTRING;
use windows::Win32::Foundation::{GENERIC_READ, GENERIC_WRITE};
use windows::Win32::Graphics::Imaging::{
    CLSID_WICImagingFactory, GUID_ContainerFormatPng, GUID_WICPixelFormat32bppBGRA,
    IWICImagingFactory, WICBitmapDitherTypeNone, WICBitmapEncoderNoCache,
    WICBitmapPaletteTypeCustom, WICDecodeMetadataCacheOnDemand,
};
use windows::Win32::System::Com::{
    CoCreateInstance, CoInitializeEx, CoUninitialize, CLSCTX_INPROC_SERVER, COINIT_MULTITHREADED,
};

use crate::text::failed;

/// COM initialized for as long as this lives. If the thread already chose another model, that one
/// serves as well.
struct Com(bool);

impl Com {
    fn enter() -> Self {
        // SAFETY: no reserved argument; paired with `CoUninitialize` only if it succeeded.
        Self(unsafe { CoInitializeEx(None, COINIT_MULTITHREADED) }.is_ok())
    }
}

impl Drop for Com {
    fn drop(&mut self) {
        if self.0 {
            // SAFETY: this thread initialized COM in `enter`.
            unsafe { CoUninitialize() };
        }
    }
}

fn factory() -> Result<IWICImagingFactory, String> {
    // SAFETY: the class of the system's imaging factory; the caller holds `Com`.
    unsafe { CoCreateInstance(&CLSID_WICImagingFactory, None, CLSCTX_INPROC_SERVER) }
        .map_err(failed("WIC factory"))
}

/// Saves BGRA pixels, as [`Painter::snapshot`](crate::Painter::snapshot) returns them.
pub fn save_png(path: &Path, pixels: &[u8], width: u32, height: u32) -> Result<(), String> {
    if pixels.len() != width as usize * height as usize * 4 {
        return Err("the pixels do not match the size".to_string());
    }
    let _com = Com::enter();
    let factory = factory()?;
    let name = HSTRING::from(path.as_os_str());
    // SAFETY: every object is created from the one before and used in the order WIC asks:
    // stream, encoder, frame, pixels, commit.
    unsafe {
        let stream = factory.CreateStream().map_err(failed("CreateStream"))?;
        stream
            .InitializeFromFilename(&name, GENERIC_WRITE.0)
            .map_err(failed("InitializeFromFilename"))?;
        let encoder = factory
            .CreateEncoder(&GUID_ContainerFormatPng, std::ptr::null())
            .map_err(failed("CreateEncoder"))?;
        encoder
            .Initialize(&stream, WICBitmapEncoderNoCache)
            .map_err(failed("Initialize encoder"))?;
        let mut frame = None;
        encoder
            .CreateNewFrame(&mut frame, std::ptr::null_mut())
            .map_err(failed("CreateNewFrame"))?;
        let frame = frame.ok_or("no frame")?;
        frame.Initialize(None).map_err(failed("Initialize frame"))?;
        frame.SetSize(width, height).map_err(failed("SetSize"))?;
        let mut format = GUID_WICPixelFormat32bppBGRA;
        frame
            .SetPixelFormat(&mut format)
            .map_err(failed("SetPixelFormat"))?;
        frame
            .WritePixels(height, width * 4, pixels)
            .map_err(failed("WritePixels"))?;
        frame.Commit().map_err(failed("Commit frame"))?;
        encoder.Commit().map_err(failed("Commit"))?;
    }
    Ok(())
}

/// Reads a PNG back as `(pixels in BGRA, width, height)`.
pub fn load_png(path: &Path) -> Result<(Vec<u8>, u32, u32), String> {
    let _com = Com::enter();
    let factory = factory()?;
    let name = HSTRING::from(path.as_os_str());
    // SAFETY: decoder, frame and converter are used in the order WIC asks; the buffer has the
    // size and stride of the picture.
    unsafe {
        let decoder = factory
            .CreateDecoderFromFilename(&name, None, GENERIC_READ, WICDecodeMetadataCacheOnDemand)
            .map_err(failed("CreateDecoderFromFilename"))?;
        let frame = decoder.GetFrame(0).map_err(failed("GetFrame"))?;
        let converter = factory
            .CreateFormatConverter()
            .map_err(failed("CreateFormatConverter"))?;
        converter
            .Initialize(
                &frame,
                &GUID_WICPixelFormat32bppBGRA,
                WICBitmapDitherTypeNone,
                None,
                0.0,
                WICBitmapPaletteTypeCustom,
            )
            .map_err(failed("Initialize converter"))?;
        let (mut width, mut height) = (0, 0);
        converter
            .GetSize(&mut width, &mut height)
            .map_err(failed("GetSize"))?;
        let mut pixels = vec![0; width as usize * height as usize * 4];
        converter
            .CopyPixels(std::ptr::null(), width * 4, &mut pixels)
            .map_err(failed("CopyPixels"))?;
        Ok((pixels, width, height))
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_saved_picture_reads_back_the_same() {
        let path = std::env::temp_dir().join(format!("fx-png-{}.png", std::process::id()));
        let pixels = [10, 20, 30, 255, 200, 100, 50, 255];
        save_png(&path, &pixels, 2, 1).unwrap();
        let (read, width, height) = load_png(&path).unwrap();
        std::fs::remove_file(&path).unwrap();
        assert_eq!((read.as_slice(), width, height), (&pixels[..], 2, 1));
    }
}
