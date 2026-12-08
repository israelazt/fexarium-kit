//! Turning each item of a list into Direct2D calls.

use fx_draw::{Draw, DrawList, Rect, Rgba, TextRun, VAlign};
use windows::Win32::Graphics::Direct2D::Common::{
    D2D1_COLOR_F, D2D1_FIGURE_BEGIN_FILLED, D2D1_FIGURE_END_CLOSED, D2D_RECT_F,
};
use windows::Win32::Graphics::Direct2D::{
    ID2D1DeviceContext, ID2D1Factory1, ID2D1SolidColorBrush, D2D1_ANTIALIAS_MODE_ALIASED,
    D2D1_DRAW_TEXT_OPTIONS_NONE, D2D1_ELLIPSE,
};
use windows::Win32::Graphics::DirectWrite::DWRITE_MEASURING_MODE_NATURAL;
use windows_numerics::{Matrix3x2, Vector2};

use crate::text::{failed, Shape, TextEngine};
use fx_draw::Measure;

pub fn color(c: Rgba) -> D2D1_COLOR_F {
    let channel = |v: u8| f32::from(v) / 255.0;
    D2D1_COLOR_F {
        r: channel(c.r),
        g: channel(c.g),
        b: channel(c.b),
        a: channel(c.a),
    }
}

fn rect(r: Rect) -> D2D_RECT_F {
    D2D_RECT_F {
        left: r.x as f32,
        top: r.y as f32,
        right: r.right() as f32,
        bottom: r.bottom() as f32,
    }
}

/// Moves what is above `pivot` to the right and what is below to the left: `lean` pixels for
/// each pixel of height.
fn leaning(lean: f32, pivot: f32) -> Matrix3x2 {
    Matrix3x2 {
        M11: 1.0,
        M12: 0.0,
        M21: -lean,
        M22: 1.0,
        M31: lean * pivot,
        M32: 0.0,
    }
}

/// What the drawing functions share, between `BeginDraw` and `EndDraw`.
pub struct Pen<'a> {
    pub context: &'a ID2D1DeviceContext,
    pub brush: &'a ID2D1SolidColorBrush,
    pub factory: &'a ID2D1Factory1,
    pub text: &'a TextEngine,
}

impl Pen<'_> {
    /// Paints the whole list, the floating layer last.
    pub fn list(&self, list: &DrawList) -> Result<(), String> {
        for item in list.items() {
            self.item(list, item)?;
        }
        Ok(())
    }

    fn item(&self, list: &DrawList, item: &Draw) -> Result<(), String> {
        match *item {
            Draw::Fill { area, color } => {
                self.set(color);
                // SAFETY: plain calls on a live context and brush.
                unsafe { self.context.FillRectangle(&rect(area), self.brush) };
            }
            Draw::Text { area, span, run } => self.text(area, list.str(span), run)?,
            Draw::Icon {
                area,
                glyph,
                size_px,
                color,
            } => self.icon(area, glyph, size_px, color)?,
            Draw::Disc { area, color } => self.disc(area, color),
            Draw::Shape { span, color } => self.shape(list.shape_points(span), color)?,
        }
        Ok(())
    }

    fn set(&self, c: Rgba) {
        // SAFETY: a live brush and a colour by reference.
        unsafe { self.brush.SetColor(&color(c)) };
    }

    fn text(&self, area: Rect, text: &str, run: TextRun) -> Result<(), String> {
        let shape = Shape {
            font: run.font,
            width: area.w,
            lines: run.lines,
            align: run.align,
        };
        let laid = self.text.layout(text, shape)?;
        let metrics = self.text.metrics(run.font);
        let line_height = match run.lines {
            fx_draw::Lines::One => 0,
            fx_draw::Lines::Wrap { line_height_px, .. } => i32::from(line_height_px),
        };
        let below_first = (laid.lines - 1) * line_height;
        let baseline = match run.valign {
            VAlign::Top => area.y + metrics.ascent,
            VAlign::Center => area.y + (area.h - below_first + metrics.cap_height) / 2,
        };
        let origin = Vector2 {
            X: area.x as f32,
            Y: (baseline as f32 - laid.baseline).round(),
        };
        // The sides are the area's; above and below there is room for accents and descenders.
        let room = i32::from(run.font.size_px) / 2;
        let top = baseline - metrics.ascent - room;
        let height = baseline + below_first + metrics.descent + room - top;
        // Leaning letters stick out of the sides.
        let lean = f32::from(run.slant_deg).to_radians().tan();
        let out = (lean * height as f32 / 2.0).ceil() as i32;
        let clip = Rect::new(area.x - out, top, area.w + 2 * out, height);
        let pivot = baseline as f32 - metrics.cap_height as f32 / 2.0;
        self.set(run.color);
        // SAFETY: plain calls on a live context, layout and brush; push and pop are paired.
        unsafe {
            self.context
                .PushAxisAlignedClip(&rect(clip), D2D1_ANTIALIAS_MODE_ALIASED);
            let mut upright = Matrix3x2::default();
            self.context.GetTransform(&mut upright);
            if run.slant_deg > 0 {
                self.context.SetTransform(&(leaning(lean, pivot) * upright));
            }
            self.context.DrawTextLayout(
                origin,
                &laid.layout,
                self.brush,
                D2D1_DRAW_TEXT_OPTIONS_NONE,
            );
            self.context.SetTransform(&upright);
            self.context.PopAxisAlignedClip();
        }
        Ok(())
    }

    fn icon(&self, area: Rect, glyph: char, size: u16, c: Rgba) -> Result<(), String> {
        let format = self.text.icon_format(size)?;
        let mut buffer = [0_u16; 2];
        let wide: &[u16] = glyph.encode_utf16(&mut buffer);
        self.set(c);
        // SAFETY: plain calls on a live context and brush; the text lives through them.
        unsafe {
            self.context.DrawText(
                wide,
                &format,
                &rect(area),
                self.brush,
                D2D1_DRAW_TEXT_OPTIONS_NONE,
                DWRITE_MEASURING_MODE_NATURAL,
            );
        }
        Ok(())
    }

    fn disc(&self, area: Rect, c: Rgba) {
        let (rx, ry) = (area.w as f32 / 2.0, area.h as f32 / 2.0);
        let ellipse = D2D1_ELLIPSE {
            point: Vector2 {
                X: area.x as f32 + rx,
                Y: area.y as f32 + ry,
            },
            radiusX: rx,
            radiusY: ry,
        };
        self.set(c);
        // SAFETY: plain calls on a live context and brush.
        unsafe { self.context.FillEllipse(&ellipse, self.brush) };
    }

    fn shape(&self, points: &[[f32; 2]], c: Rgba) -> Result<(), String> {
        let at = |p: &[f32; 2]| Vector2 { X: p[0], Y: p[1] };
        let Some((first, rest)) = points.split_first() else {
            return Ok(());
        };
        let rest: Vec<Vector2> = rest.iter().map(at).collect();
        // SAFETY: a live factory.
        let geometry =
            unsafe { self.factory.CreatePathGeometry() }.map_err(failed("CreatePathGeometry"))?;
        // SAFETY: a new geometry, opened once.
        let sink = unsafe { geometry.Open() }.map_err(failed("Open"))?;
        // SAFETY: one figure, begun, filled with lines, ended and closed; the points live
        // through the calls.
        unsafe {
            sink.BeginFigure(at(first), D2D1_FIGURE_BEGIN_FILLED);
            sink.AddLines(&rest);
            sink.EndFigure(D2D1_FIGURE_END_CLOSED);
            sink.Close().map_err(failed("Close"))?;
        }
        self.set(c);
        // SAFETY: plain calls on a live context, geometry and brush.
        unsafe { self.context.FillGeometry(&geometry, self.brush, None) };
        Ok(())
    }
}
