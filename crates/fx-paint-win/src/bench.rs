//! What painting a list costs on this machine's graphics card, for the budgets.

use std::time::Instant;

use fx_draw::{DrawList, Rgba};
use windows::Win32::Graphics::Direct3D11::{
    ID3D11Device, ID3D11DeviceContext, ID3D11Query, D3D11_QUERY,
    D3D11_QUERY_DATA_TIMESTAMP_DISJOINT, D3D11_QUERY_DESC, D3D11_QUERY_TIMESTAMP,
    D3D11_QUERY_TIMESTAMP_DISJOINT,
};

use crate::text::failed;
use crate::{device, Painter};

/// Frame times in microseconds: median and 99th percentile.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Percentiles {
    /// Median.
    pub p50: f64,
    /// 99th percentile.
    pub p99: f64,
}

impl Percentiles {
    /// Of a set of samples, in any order.
    pub fn of(mut samples: Vec<f64>) -> Self {
        samples.sort_by(f64::total_cmp);
        let at = |share: usize| {
            let index = (samples.len() * share / 100).min(samples.len().saturating_sub(1));
            samples.get(index).copied().unwrap_or(0.0)
        };
        Self {
            p50: at(50),
            p99: at(99),
        }
    }
}

/// The costs of painting one list.
#[derive(Debug, Clone, Copy)]
pub struct PaintTimes {
    /// CPU time of a frame that is drawn.
    pub cpu: Percentiles,
    /// Graphics card time of a frame that is drawn.
    pub gpu: Percentiles,
    /// CPU time of a frame that is the same as the one before.
    pub repeated: Percentiles,
}

fn query(device: &ID3D11Device, kind: D3D11_QUERY) -> Result<ID3D11Query, String> {
    let desc = D3D11_QUERY_DESC {
        Query: kind,
        MiscFlags: 0,
    };
    let mut out = None;
    // SAFETY: a live device, a full description and a place for the query.
    unsafe { device.CreateQuery(&desc, Some(&mut out)) }.map_err(failed("CreateQuery"))?;
    out.ok_or_else(|| "CreateQuery gave no query".to_string())
}

/// Waits for a query. `ready` says whether the value was written: until then the call
/// succeeds without writing.
fn wait<T: Copy>(
    context: &ID3D11DeviceContext,
    query: &ID3D11Query,
    mut value: T,
    ready: impl Fn(&T) -> bool,
) -> Result<T, String> {
    let size = u32::try_from(size_of::<T>()).map_err(|e| e.to_string())?;
    let started = Instant::now();
    while !ready(&value) {
        // SAFETY: the pointer is to a `T` of exactly `size` bytes, the type of this query.
        unsafe { context.GetData(query, Some(std::ptr::from_mut(&mut value).cast()), size, 0) }
            .map_err(failed("GetData"))?;
        if started.elapsed().as_secs() > 2 {
            return Err("the graphics card did not answer".to_string());
        }
    }
    Ok(value)
}

/// Paints `list` `frames` times at `width` × `height` on the graphics card.
pub fn time_paint(
    list: &DrawList,
    (width, height): (u32, u32),
    frames: usize,
    icons: Option<&'static [u8]>,
) -> Result<PaintTimes, String> {
    let device = device::hardware()?;
    let mut painter = Painter::new(&device, icons)?;
    let target = device::render_texture(&device, width, height)?;
    // SAFETY: a live device.
    let context = unsafe { device.GetImmediateContext() }.map_err(failed("context"))?;
    let disjoint = query(&device, D3D11_QUERY_TIMESTAMP_DISJOINT)?;
    let (begin, end) = (
        query(&device, D3D11_QUERY_TIMESTAMP)?,
        query(&device, D3D11_QUERY_TIMESTAMP)?,
    );
    let clear = Some(Rgba::hex(0));
    // The first frames fill the caches and are not the cost of a frame.
    for _ in 0..8 {
        painter.invalidate();
        painter.paint(list, &target, clear)?;
    }
    let (mut cpu, mut gpu, mut repeated) = (Vec::new(), Vec::new(), Vec::new());
    for _ in 0..frames {
        painter.invalidate();
        // SAFETY: queries of this device, begun and ended in order.
        unsafe {
            context.Begin(&disjoint);
            context.End(&begin);
        }
        let started = Instant::now();
        painter.paint(list, &target, clear)?;
        cpu.push(started.elapsed().as_secs_f64() * 1e6);
        // SAFETY: closes the queries above and sends the work to the card.
        unsafe {
            context.End(&end);
            context.End(&disjoint);
            context.Flush();
        }
        let clock = wait(
            &context,
            &disjoint,
            D3D11_QUERY_DATA_TIMESTAMP_DISJOINT::default(),
            |d| d.Frequency != 0,
        )?;
        let from = wait(&context, &begin, u64::MAX, |&v| v != u64::MAX)?;
        let to = wait(&context, &end, u64::MAX, |&v| v != u64::MAX)?;
        if !clock.Disjoint.as_bool() {
            gpu.push((to.saturating_sub(from)) as f64 / clock.Frequency as f64 * 1e6);
        }
        let started = Instant::now();
        painter.paint(list, &target, clear)?;
        repeated.push(started.elapsed().as_secs_f64() * 1e6);
    }
    Ok(PaintTimes {
        cpu: Percentiles::of(cpu),
        gpu: Percentiles::of(gpu),
        repeated: Percentiles::of(repeated),
    })
}
