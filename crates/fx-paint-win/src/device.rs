//! Direct3D: the device, the window's swap chain and reading a texture back.

use windows::core::Interface;
use windows::Win32::Foundation::{HMODULE, HWND};
use windows::Win32::Graphics::Direct3D::{
    D3D_DRIVER_TYPE, D3D_DRIVER_TYPE_HARDWARE, D3D_DRIVER_TYPE_WARP,
};
use windows::Win32::Graphics::Direct3D11::{
    D3D11CreateDevice, ID3D11Device, ID3D11Texture2D, D3D11_BIND_RENDER_TARGET,
    D3D11_CPU_ACCESS_READ, D3D11_CREATE_DEVICE_BGRA_SUPPORT, D3D11_MAPPED_SUBRESOURCE,
    D3D11_MAP_READ, D3D11_SDK_VERSION, D3D11_TEXTURE2D_DESC, D3D11_USAGE_DEFAULT,
    D3D11_USAGE_STAGING,
};
use windows::Win32::Graphics::Dxgi::Common::{
    DXGI_ALPHA_MODE_IGNORE, DXGI_FORMAT_B8G8R8A8_UNORM, DXGI_SAMPLE_DESC,
};
use windows::Win32::Graphics::Dxgi::{
    IDXGIDevice, IDXGIFactory2, IDXGISwapChain1, DXGI_SCALING_NONE, DXGI_SWAP_CHAIN_DESC1,
    DXGI_SWAP_EFFECT_FLIP_DISCARD, DXGI_USAGE_RENDER_TARGET_OUTPUT,
};

use crate::text::failed;

fn create(driver: D3D_DRIVER_TYPE) -> Result<ID3D11Device, String> {
    let mut device = None;
    // SAFETY: no adapter, no software module, and a place for the device.
    unsafe {
        D3D11CreateDevice(
            None,
            driver,
            HMODULE::default(),
            D3D11_CREATE_DEVICE_BGRA_SUPPORT,
            None,
            D3D11_SDK_VERSION,
            Some(&mut device),
            None,
            None,
        )
    }
    .map_err(failed("D3D11CreateDevice"))?;
    device.ok_or_else(|| "D3D11CreateDevice gave no device".to_string())
}

/// The graphics card, or the software renderer if there is none.
pub fn hardware() -> Result<ID3D11Device, String> {
    create(D3D_DRIVER_TYPE_HARDWARE).or_else(|_| create(D3D_DRIVER_TYPE_WARP))
}

/// The software renderer: the same pixels on any machine.
pub fn software() -> Result<ID3D11Device, String> {
    create(D3D_DRIVER_TYPE_WARP)
}

pub fn swap_chain(
    device: &ID3D11Device,
    hwnd: isize,
    width: u32,
    height: u32,
) -> Result<IDXGISwapChain1, String> {
    let dxgi: IDXGIDevice = device.cast().map_err(failed("IDXGIDevice"))?;
    // SAFETY: a live device.
    let adapter = unsafe { dxgi.GetAdapter() }.map_err(failed("GetAdapter"))?;
    // SAFETY: the parent of an adapter is its factory.
    let factory: IDXGIFactory2 = unsafe { adapter.GetParent() }.map_err(failed("GetParent"))?;
    let description = DXGI_SWAP_CHAIN_DESC1 {
        Width: width.max(1),
        Height: height.max(1),
        Format: DXGI_FORMAT_B8G8R8A8_UNORM,
        SampleDesc: DXGI_SAMPLE_DESC {
            Count: 1,
            Quality: 0,
        },
        BufferUsage: DXGI_USAGE_RENDER_TARGET_OUTPUT,
        BufferCount: 2,
        Scaling: DXGI_SCALING_NONE,
        SwapEffect: DXGI_SWAP_EFFECT_FLIP_DISCARD,
        AlphaMode: DXGI_ALPHA_MODE_IGNORE,
        ..Default::default()
    };
    // SAFETY: a live device and factory; a window handle that is not valid makes the call fail.
    unsafe {
        factory.CreateSwapChainForHwnd(device, HWND(hwnd as *mut _), &description, None, None)
    }
    .map_err(failed("CreateSwapChainForHwnd"))
}

fn texture(device: &ID3D11Device, desc: &D3D11_TEXTURE2D_DESC) -> Result<ID3D11Texture2D, String> {
    let mut out = None;
    // SAFETY: a live device, a full description and a place for the texture.
    unsafe { device.CreateTexture2D(desc, None, Some(&mut out)) }
        .map_err(failed("CreateTexture2D"))?;
    out.ok_or_else(|| "CreateTexture2D gave no texture".to_string())
}

fn description(width: u32, height: u32) -> D3D11_TEXTURE2D_DESC {
    D3D11_TEXTURE2D_DESC {
        Width: width.max(1),
        Height: height.max(1),
        MipLevels: 1,
        ArraySize: 1,
        Format: DXGI_FORMAT_B8G8R8A8_UNORM,
        SampleDesc: DXGI_SAMPLE_DESC {
            Count: 1,
            Quality: 0,
        },
        Usage: D3D11_USAGE_DEFAULT,
        BindFlags: D3D11_BIND_RENDER_TARGET.0 as u32,
        CPUAccessFlags: 0,
        MiscFlags: 0,
    }
}

/// A BGRA texture that can be painted on.
pub fn render_texture(
    device: &ID3D11Device,
    width: u32,
    height: u32,
) -> Result<ID3D11Texture2D, String> {
    texture(device, &description(width, height))
}

/// The pixels of a BGRA texture, row by row from the top, 4 bytes each.
pub fn read_back(
    device: &ID3D11Device,
    source: &ID3D11Texture2D,
    width: u32,
    height: u32,
) -> Result<Vec<u8>, String> {
    let staging = texture(
        device,
        &D3D11_TEXTURE2D_DESC {
            Usage: D3D11_USAGE_STAGING,
            BindFlags: 0,
            CPUAccessFlags: D3D11_CPU_ACCESS_READ.0 as u32,
            ..description(width, height)
        },
    )?;
    // SAFETY: a live device.
    let context = unsafe { device.GetImmediateContext() }.map_err(failed("context"))?;
    let mut mapped = D3D11_MAPPED_SUBRESOURCE::default();
    // SAFETY: two textures of the same size and format; the staging one is mapped for reading.
    unsafe {
        context.CopyResource(&staging, source);
        context
            .Map(&staging, 0, D3D11_MAP_READ, 0, Some(&mut mapped))
            .map_err(failed("Map"))?;
    }
    let (row, stride) = (width as usize * 4, mapped.RowPitch as usize);
    let mut pixels = Vec::with_capacity(row * height as usize);
    for y in 0..height as usize {
        // SAFETY: a mapped texture holds `height` rows of `RowPitch` bytes, at least `row` long.
        let line =
            unsafe { std::slice::from_raw_parts(mapped.pData.cast::<u8>().add(y * stride), row) };
        pixels.extend_from_slice(line);
    }
    // SAFETY: closes the Map above.
    unsafe { context.Unmap(&staging, 0) };
    Ok(pixels)
}
