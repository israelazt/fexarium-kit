//! Making a DirectWrite layout: alignment, cutting with "…", wrapping, letter spacing and
//! tabular figures.

use fx_draw::{Align, Font, Lines, Metrics};
use windows::core::Interface;
use windows::Win32::Graphics::DirectWrite::{
    IDWriteFactory5, IDWriteTextFormat, IDWriteTextLayout, IDWriteTextLayout1, DWRITE_LINE_METRICS,
    DWRITE_LINE_SPACING_METHOD_UNIFORM, DWRITE_TEXT_ALIGNMENT_CENTER,
    DWRITE_TEXT_ALIGNMENT_LEADING, DWRITE_TEXT_ALIGNMENT_TRAILING, DWRITE_TEXT_METRICS,
    DWRITE_TEXT_RANGE, DWRITE_TRIMMING, DWRITE_TRIMMING_GRANULARITY_CHARACTER,
    DWRITE_WORD_WRAPPING_NO_WRAP, DWRITE_WORD_WRAPPING_WRAP,
};

use super::face::Design;
use super::failed;

/// A width with room for any line: what measuring uses.
pub const UNBOUNDED: i32 = 100_000;

/// What a layout depends on, besides the text.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub struct Shape {
    pub font: Font,
    pub width: i32,
    pub lines: Lines,
    pub align: Align,
}

/// A layout ready to draw.
#[derive(Clone)]
pub struct Laid {
    pub layout: IDWriteTextLayout,
    /// The width of the widest line, rounded up.
    pub width: i32,
    /// Lines that are shown.
    pub lines: i32,
    /// Where the first baseline falls below the origin of the layout.
    pub baseline: f32,
}

pub struct Ingredients<'a> {
    pub factory: &'a IDWriteFactory5,
    pub format: &'a IDWriteTextFormat,
    pub metrics: Metrics,
    pub design: Design,
}

pub fn lay(with: &Ingredients<'_>, text: &str, shape: Shape) -> Result<Laid, String> {
    let wide: Vec<u16> = text.encode_utf16().collect();
    let height = match shape.lines {
        Lines::One => f32::from(shape.font.size_px) * 4.0,
        Lines::Wrap {
            line_height_px,
            max,
        } => f32::from(line_height_px) * f32::from(max),
    };
    // SAFETY: a live factory and format; the text lives through the call.
    let layout = unsafe {
        with.factory
            .CreateTextLayout(&wide, with.format, shape.width.max(0) as f32, height)
    }
    .map_err(failed("CreateTextLayout"))?;
    set_flow(&layout, with, shape)?;
    set_spacing(&layout, with.design, shape.font, &wide)?;
    describe(layout, shape.lines)
}

fn set_flow(
    layout: &IDWriteTextLayout,
    with: &Ingredients<'_>,
    shape: Shape,
) -> Result<(), String> {
    let alignment = match shape.align {
        Align::Start => DWRITE_TEXT_ALIGNMENT_LEADING,
        Align::Center => DWRITE_TEXT_ALIGNMENT_CENTER,
        Align::End => DWRITE_TEXT_ALIGNMENT_TRAILING,
    };
    // SAFETY: plain calls on a live layout.
    unsafe {
        layout
            .SetTextAlignment(alignment)
            .map_err(failed("SetTextAlignment"))?;
        let wrapping = match shape.lines {
            Lines::One => DWRITE_WORD_WRAPPING_NO_WRAP,
            Lines::Wrap { .. } => DWRITE_WORD_WRAPPING_WRAP,
        };
        layout
            .SetWordWrapping(wrapping)
            .map_err(failed("SetWordWrapping"))?;
    }
    if let Lines::Wrap { line_height_px, .. } = shape.lines {
        let spacing = f32::from(line_height_px);
        let m = with.metrics;
        let baseline = m.ascent as f32 + (spacing - (m.ascent + m.descent) as f32) / 2.0;
        // SAFETY: a plain call on a live layout.
        unsafe { layout.SetLineSpacing(DWRITE_LINE_SPACING_METHOD_UNIFORM, spacing, baseline) }
            .map_err(failed("SetLineSpacing"))?;
    }
    if shape.width < UNBOUNDED {
        let trimming = DWRITE_TRIMMING {
            granularity: DWRITE_TRIMMING_GRANULARITY_CHARACTER,
            delimiter: 0,
            delimiterCount: 0,
        };
        // SAFETY: a live factory and format.
        let sign = unsafe { with.factory.CreateEllipsisTrimmingSign(with.format) }
            .map_err(failed("CreateEllipsisTrimmingSign"))?;
        // SAFETY: the sign is alive through the call and the layout keeps its own reference.
        unsafe { layout.SetTrimming(&trimming, &sign) }.map_err(failed("SetTrimming"))?;
    }
    Ok(())
}

/// Letter spacing, and figures padded to the width of the widest one. The interface font has no
/// tabular figures of its own, so the padding is added here.
fn set_spacing(
    layout: &IDWriteTextLayout,
    design: Design,
    font: Font,
    wide: &[u16],
) -> Result<(), String> {
    if font.tracking == 0 && !font.tabular {
        return Ok(());
    }
    let layout: IDWriteTextLayout1 = layout.cast().map_err(failed("IDWriteTextLayout1"))?;
    let size = f32::from(font.size_px);
    let tracking = size * f32::from(font.tracking) / 1000.0;
    let all = DWRITE_TEXT_RANGE {
        startPosition: 0,
        length: wide.len() as u32,
    };
    // SAFETY: a plain call on a live layout.
    unsafe { layout.SetCharacterSpacing(0.0, tracking, 0.0, all) }
        .map_err(failed("SetCharacterSpacing"))?;
    if !font.tabular {
        return Ok(());
    }
    // SAFETY: a plain call on a live layout.
    unsafe { layout.SetPairKerning(false, all) }.map_err(failed("SetPairKerning"))?;
    let widest = design.figures.iter().copied().fold(0.0, f32::max);
    for (at, unit) in wide.iter().enumerate() {
        let Some(figure) = unit.checked_sub(u16::from(b'0')).filter(|f| *f < 10) else {
            continue;
        };
        let half = (widest - design.figures[usize::from(figure)]) * size / design.per_em / 2.0;
        let one = DWRITE_TEXT_RANGE {
            startPosition: at as u32,
            length: 1,
        };
        // SAFETY: a plain call on a live layout, on a range inside the text.
        unsafe { layout.SetCharacterSpacing(half, half + tracking, 0.0, one) }
            .map_err(failed("SetCharacterSpacing"))?;
    }
    Ok(())
}

fn describe(layout: IDWriteTextLayout, lines: Lines) -> Result<Laid, String> {
    let mut metrics = DWRITE_TEXT_METRICS::default();
    // SAFETY: a live layout and a place for the metrics.
    unsafe { layout.GetMetrics(&mut metrics) }.map_err(failed("GetMetrics"))?;
    let mut rows = vec![DWRITE_LINE_METRICS::default(); metrics.lineCount.max(1) as usize];
    let mut count = 0_u32;
    // SAFETY: the slice has room for every line the layout reported.
    unsafe { layout.GetLineMetrics(Some(&mut rows), &mut count) }
        .map_err(failed("GetLineMetrics"))?;
    let shown = match lines {
        Lines::One => 1,
        Lines::Wrap { max, .. } => metrics.lineCount.clamp(1, u32::from(max.max(1))),
    };
    Ok(Laid {
        width: metrics.widthIncludingTrailingWhitespace.ceil() as i32,
        lines: shown as i32,
        baseline: rows.first().map_or(0.0, |r| r.baseline),
        layout,
    })
}
