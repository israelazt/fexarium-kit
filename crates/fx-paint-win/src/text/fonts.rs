//! The fonts the kit carries, loaded from memory as a collection only this process sees. They are
//! never installed or written to disk.

use windows::core::{IUnknown, Interface};
use windows::Win32::Graphics::DirectWrite::{
    IDWriteFactory5, IDWriteFontCollection, IDWriteInMemoryFontFileLoader,
};

use super::failed;

/// The collection, and the loader its files are read with, which is taken back from the factory
/// when this goes.
pub struct Embedded {
    pub collection: IDWriteFontCollection,
    factory: IDWriteFactory5,
    loader: IDWriteInMemoryFontFileLoader,
}

impl Embedded {
    pub fn load(factory: &IDWriteFactory5, files: &[&'static [u8]]) -> Result<Self, String> {
        // SAFETY: a plain call on a live factory.
        let loader = unsafe { factory.CreateInMemoryFontFileLoader() }
            .map_err(failed("CreateInMemoryFontFileLoader"))?;
        // SAFETY: the loader is alive and is taken back in `unregister` before it goes.
        unsafe { factory.RegisterFontFileLoader(&loader) }
            .map_err(failed("RegisterFontFileLoader"))?;
        match collection(factory, &loader, files) {
            Ok(collection) => Ok(Self {
                collection,
                factory: factory.clone(),
                loader,
            }),
            Err(error) => {
                unregister(factory, &loader);
                Err(error)
            }
        }
    }
}

impl Drop for Embedded {
    fn drop(&mut self) {
        unregister(&self.factory, &self.loader);
    }
}

fn unregister(factory: &IDWriteFactory5, loader: &IDWriteInMemoryFontFileLoader) {
    // SAFETY: the loader registered with this factory. A failure leaves it registered until the
    // process ends, which is harmless.
    let _ = unsafe { factory.UnregisterFontFileLoader(loader) };
}

fn collection(
    factory: &IDWriteFactory5,
    loader: &IDWriteInMemoryFontFileLoader,
    files: &[&'static [u8]],
) -> Result<IDWriteFontCollection, String> {
    // SAFETY: a plain call on a live factory.
    let builder =
        unsafe { factory.CreateFontSetBuilder() }.map_err(failed("CreateFontSetBuilder"))?;
    for bytes in files {
        let length = u32::try_from(bytes.len()).map_err(|_| "a font is too large".to_string())?;
        // SAFETY: the bytes are static, so they outlive the file that points at them, and
        // `length` is theirs.
        let file = unsafe {
            loader.CreateInMemoryFontFileReference(
                factory,
                bytes.as_ptr().cast(),
                length,
                None::<&IUnknown>,
            )
        }
        .map_err(failed("CreateInMemoryFontFileReference"))?;
        // SAFETY: the file is alive through the call.
        unsafe { builder.AddFontFile(&file) }.map_err(failed("AddFontFile"))?;
    }
    // SAFETY: a plain call on a live builder.
    let set = unsafe { builder.CreateFontSet() }.map_err(failed("CreateFontSet"))?;
    // SAFETY: the set is alive through the call.
    let collection = unsafe { factory.CreateFontCollectionFromFontSet(&set) }
        .map_err(failed("CreateFontCollectionFromFontSet"))?;
    collection.cast().map_err(failed("IDWriteFontCollection"))
}
