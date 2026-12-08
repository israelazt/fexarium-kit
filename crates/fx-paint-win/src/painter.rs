//! The painter.

use std::mem::ManuallyDrop;

use fx_draw::{DrawList, Font, Measure, Metrics, Rgba};
use windows::core::Interface;
use windows::Win32::Graphics::Direct2D::Common::{
    D2D1_ALPHA_MODE_PREMULTIPLIED, D2D1_PIXEL_FORMAT,
};
use windows::Win32::Graphics::Direct2D::{
    D2D1CreateFactory, ID2D1Bitmap1, ID2D1DeviceContext, ID2D1Factory1, ID2D1SolidColorBrush,
    D2D1_BITMAP_OPTIONS_CANNOT_DRAW, D2D1_BITMAP_OPTIONS_TARGET, D2D1_BITMAP_PROPERTIES1,
    D2D1_DEVICE_CONTEXT_OPTIONS_NONE, D2D1_FACTORY_TYPE_SINGLE_THREADED,
    D2D1_TEXT_ANTIALIAS_MODE_GRAYSCALE,
};
use windows::Win32::Graphics::Direct3D11::{ID3D11Device, ID3D11Texture2D, D3D11_TEXTURE2D_DESC};
use windows::Win32::Graphics::Dxgi::Common::DXGI_FORMAT_UNKNOWN;
use windows::Win32::Graphics::Dxgi::{
    IDXGIDevice, IDXGISurface, IDXGISwapChain1, DXGI_PRESENT, DXGI_SWAP_CHAIN_FLAG,
};

use crate::device;
use crate::pen::{color, Pen};
use crate::text::{failed, TextEngine};

/// What a call to paint did.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Painted {
    /// The list was drawn.
    Drawn,
    /// The list is the one already on the target: the GPU was not touched.
    Skipped,
}

/// The target being painted on, and what is on it.
struct Surface {
    texture: ID3D11Texture2D,
    bitmap: ID2D1Bitmap1,
}

/// Paints draw lists and measures their text.
pub struct Painter {
    context: ID2D1DeviceContext,
    brush: ID2D1SolidColorBrush,
    factory: ID2D1Factory1,
    text: TextEngine,
    surface: Option<Surface>,
    /// What is on `surface`, valid when `shown` is set.
    last: DrawList,
    shown: Option<Option<Rgba>>,
    window: Option<IDXGISwapChain1>,
    device: ID3D11Device,
}

impl Painter {
    /// A painter on the app's own Direct3D 11 device, which must have been created with
    /// `D3D11_CREATE_DEVICE_BGRA_SUPPORT`. `icons` is the app's cut of the Lucide font.
    pub fn new(device: &ID3D11Device, icons: Option<&'static [u8]>) -> Result<Self, String> {
        // SAFETY: only the kind of factory is given.
        let factory: ID2D1Factory1 =
            unsafe { D2D1CreateFactory(D2D1_FACTORY_TYPE_SINGLE_THREADED, None) }
                .map_err(failed("D2D1CreateFactory"))?;
        let dxgi: IDXGIDevice = device.cast().map_err(failed("IDXGIDevice"))?;
        // SAFETY: a live factory and DXGI device.
        let d2d = unsafe { factory.CreateDevice(&dxgi) }.map_err(failed("CreateDevice"))?;
        // SAFETY: a live Direct2D device.
        let context = unsafe { d2d.CreateDeviceContext(D2D1_DEVICE_CONTEXT_OPTIONS_NONE) }
            .map_err(failed("CreateDeviceContext"))?;
        // SAFETY: coordinates are physical pixels, so one unit is one pixel.
        unsafe {
            context.SetDpi(96.0, 96.0);
            context.SetTextAntialiasMode(D2D1_TEXT_ANTIALIAS_MODE_GRAYSCALE);
        }
        // SAFETY: a live context.
        let brush = unsafe { context.CreateSolidColorBrush(&color(Rgba::default()), None) }
            .map_err(failed("CreateSolidColorBrush"))?;
        Ok(Self {
            context,
            brush,
            factory,
            text: TextEngine::new(icons)?,
            surface: None,
            last: DrawList::default(),
            shown: None,
            window: None,
            device: device.clone(),
        })
    }

    /// A painter that owns its device and a swap chain on the window with this handle (an
    /// `HWND`), `width` × `height` physical pixels. Use [`present`](Self::present) and
    /// [`resize`](Self::resize).
    pub fn for_window(
        hwnd: isize,
        width: u32,
        height: u32,
        icons: Option<&'static [u8]>,
    ) -> Result<Self, String> {
        let device = device::hardware()?;
        let chain = device::swap_chain(&device, hwnd, width, height)?;
        let mut painter = Self::new(&device, icons)?;
        painter.window = Some(chain);
        Ok(painter)
    }

    /// A painter on the software renderer, for [`snapshot`](Self::snapshot) and tests: the same
    /// pixels on any machine.
    pub fn offscreen(icons: Option<&'static [u8]>) -> Result<Self, String> {
        Self::new(&device::software()?, icons)
    }

    /// Paints `list` on a texture of the app's device, clearing it first if `clear` is given.
    ///
    /// Returns [`Painted::Skipped`] when the same list is already on the same texture. An app that
    /// draws other things under the interface (video) calls [`invalidate`](Self::invalidate)
    /// each time it does.
    pub fn paint(
        &mut self,
        list: &DrawList,
        target: &ID3D11Texture2D,
        clear: Option<Rgba>,
    ) -> Result<Painted, String> {
        let same_target = self.surface.as_ref().is_some_and(|s| s.texture == *target);
        if same_target && self.shown == Some(clear) && *list == self.last {
            return Ok(Painted::Skipped);
        }
        if !same_target {
            self.release_target();
            self.surface = Some(Surface {
                texture: target.clone(),
                bitmap: self.bitmap_of(target)?,
            });
        }
        self.shown = None;
        let bitmap = self.surface.as_ref().map(|s| s.bitmap.clone());
        self.render(list, bitmap.as_ref(), clear)?;
        self.last.clone_from(list);
        self.shown = Some(clear);
        self.text.end_frame();
        Ok(Painted::Drawn)
    }

    /// Paints and shows one frame on the window of [`for_window`](Self::for_window).
    pub fn present(&mut self, list: &DrawList, clear: Rgba) -> Result<Painted, String> {
        let chain = self.window.clone().ok_or("this painter has no window")?;
        // SAFETY: buffer 0 of a flip chain is always the one to paint on.
        let buffer: ID3D11Texture2D = unsafe { chain.GetBuffer(0) }.map_err(failed("GetBuffer"))?;
        let painted = self.paint(list, &buffer, Some(clear))?;
        if painted == Painted::Drawn {
            // SAFETY: a live swap chain; no waiting for the vertical blank.
            unsafe { chain.Present(0, DXGI_PRESENT(0)) }
                .ok()
                .map_err(failed("Present"))?;
        }
        Ok(painted)
    }

    /// Follows a new size of the window.
    pub fn resize(&mut self, width: u32, height: u32) -> Result<(), String> {
        self.release_target();
        let Some(chain) = &self.window else {
            return Ok(());
        };
        // SAFETY: every reference to the buffers was released above.
        unsafe {
            chain.ResizeBuffers(
                0,
                width.max(1),
                height.max(1),
                DXGI_FORMAT_UNKNOWN,
                DXGI_SWAP_CHAIN_FLAG(0),
            )
        }
        .map_err(failed("ResizeBuffers"))
    }

    /// Forgets what is on the target, so the next paint draws even if the list did not change.
    pub fn invalidate(&mut self) {
        self.shown = None;
    }

    /// Lets go of the app's texture, which an app does before resizing its own swap chain.
    pub fn release_target(&mut self) {
        self.shown = None;
        self.surface = None;
        // SAFETY: no drawing is in progress between calls.
        unsafe { self.context.SetTarget(None) };
    }

    /// Paints `list` off screen and returns its pixels: `width` × `height`, BGRA, row by row.
    pub fn snapshot(
        &mut self,
        list: &DrawList,
        width: u32,
        height: u32,
        clear: Rgba,
    ) -> Result<Vec<u8>, String> {
        self.release_target();
        let texture = device::render_texture(&self.device, width, height)?;
        let bitmap = self.bitmap_of(&texture)?;
        self.render(list, Some(&bitmap), Some(clear))?;
        // SAFETY: lets go of the bitmap before it is read.
        unsafe { self.context.SetTarget(None) };
        self.text.end_frame();
        device::read_back(&self.device, &texture, width, height)
    }

    fn bitmap_of(&self, texture: &ID3D11Texture2D) -> Result<ID2D1Bitmap1, String> {
        let mut desc = D3D11_TEXTURE2D_DESC::default();
        // SAFETY: a live texture and a place for its description.
        unsafe { texture.GetDesc(&mut desc) };
        let surface: IDXGISurface = texture.cast().map_err(failed("IDXGISurface"))?;
        let properties = D2D1_BITMAP_PROPERTIES1 {
            pixelFormat: D2D1_PIXEL_FORMAT {
                format: desc.Format,
                alphaMode: D2D1_ALPHA_MODE_PREMULTIPLIED,
            },
            dpiX: 96.0,
            dpiY: 96.0,
            bitmapOptions: D2D1_BITMAP_OPTIONS_TARGET | D2D1_BITMAP_OPTIONS_CANNOT_DRAW,
            colorContext: ManuallyDrop::new(None),
        };
        // SAFETY: a live context and surface of the same device.
        unsafe {
            self.context
                .CreateBitmapFromDxgiSurface(&surface, Some(&properties))
        }
        .map_err(failed("CreateBitmapFromDxgiSurface"))
    }

    fn render(
        &self,
        list: &DrawList,
        target: Option<&ID2D1Bitmap1>,
        clear: Option<Rgba>,
    ) -> Result<(), String> {
        let pen = Pen {
            context: &self.context,
            brush: &self.brush,
            factory: &self.factory,
            text: &self.text,
        };
        // SAFETY: a live context; BeginDraw is closed by the EndDraw below on every path.
        unsafe {
            match target {
                Some(bitmap) => self.context.SetTarget(bitmap),
                None => self.context.SetTarget(None),
            }
            self.context.BeginDraw();
            if let Some(clear) = clear {
                self.context.Clear(Some(&color(clear)));
            }
        }
        let drawn = pen.list(list);
        // SAFETY: closes the BeginDraw above.
        let ended = unsafe { self.context.EndDraw(None, None) }.map_err(failed("EndDraw"));
        drawn.and(ended)
    }
}

impl Measure for Painter {
    fn width(&self, text: &str, font: Font) -> i32 {
        self.text.width(text, font)
    }

    fn metrics(&self, font: Font) -> Metrics {
        self.text.metrics(font)
    }

    fn wrapped_height(&self, text: &str, font: Font, width: i32, line_height: i32) -> i32 {
        self.text.wrapped_height(text, font, width, line_height)
    }
}

#[cfg(test)]
mod tests;
