//! The letters: formats, cached layouts and metrics. What was not used in the last painted frame
//! leaves the cache, so it never grows past what is on screen.

mod face;
#[cfg(feature = "extended-scripts")]
mod fallback;
mod fonts;
mod layout;

use std::cell::{Cell, RefCell};
use std::collections::HashMap;
use std::hash::{DefaultHasher, Hash, Hasher};

use fx_draw::{Align, Family, Font, Lines, Measure, Metrics, Weight};
use windows::core::HSTRING;
use windows::Win32::Graphics::DirectWrite::{
    DWriteCreateFactory, IDWriteFactory5, IDWriteTextFormat, DWRITE_FACTORY_TYPE_SHARED,
    DWRITE_FONT_STRETCH, DWRITE_FONT_STRETCH_CONDENSED, DWRITE_FONT_STRETCH_NORMAL,
    DWRITE_FONT_STYLE_NORMAL, DWRITE_FONT_WEIGHT, DWRITE_PARAGRAPH_ALIGNMENT_CENTER,
    DWRITE_TEXT_ALIGNMENT_CENTER,
};

use face::Design;
use fonts::Embedded;
pub use layout::{Laid, Shape, UNBOUNDED};

pub(crate) fn failed(call: &'static str) -> impl Fn(windows::core::Error) -> String {
    move |error| format!("{call}: {error}")
}

/// The names the collection groups the files under.
const WORDS: &str = "Saira";
const MONO: &str = "Iosevka Charon Mono";
const ICONS: &str = "lucide";

#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
enum Face {
    Words(Family),
    Icons,
}

pub struct TextEngine {
    factory: IDWriteFactory5,
    formats: RefCell<HashMap<(Face, Weight, u16), IDWriteTextFormat>>,
    designs: RefCell<HashMap<(Family, Weight), Design>>,
    layouts: RefCell<HashMap<(u64, Shape), (Laid, u64)>>,
    frame: Cell<u64>,
    /// How many layouts DirectWrite was asked for, for tests.
    made: Cell<usize>,
    #[cfg(feature = "extended-scripts")]
    fallback: windows::Win32::Graphics::DirectWrite::IDWriteFontFallback,
    /// Last, so that the formats go before what reads their files.
    own: Embedded,
}

fn family_of(face: Face) -> (&'static str, DWRITE_FONT_STRETCH) {
    match face {
        Face::Words(Family::Ui) => (WORDS, DWRITE_FONT_STRETCH_CONDENSED),
        Face::Words(Family::Mono) => (MONO, DWRITE_FONT_STRETCH_NORMAL),
        Face::Icons => (ICONS, DWRITE_FONT_STRETCH_NORMAL),
    }
}

fn weight_of(weight: Weight) -> DWRITE_FONT_WEIGHT {
    DWRITE_FONT_WEIGHT(i32::from(weight.value()))
}

impl TextEngine {
    pub fn new(icons: Option<&'static [u8]>) -> Result<Self, String> {
        // SAFETY: it only takes the kind of factory.
        let factory: IDWriteFactory5 = unsafe { DWriteCreateFactory(DWRITE_FACTORY_TYPE_SHARED) }
            .map_err(failed("DWriteCreateFactory"))?;
        let files: Vec<&'static [u8]> = fx_assets::text_fonts().chain(icons).collect();
        let own = Embedded::load(&factory, &files)?;
        #[cfg(feature = "extended-scripts")]
        let fallback = fallback::inter(&factory, &own.collection)?;
        Ok(Self {
            #[cfg(feature = "extended-scripts")]
            fallback,
            factory,
            formats: RefCell::default(),
            designs: RefCell::default(),
            layouts: RefCell::default(),
            frame: Cell::new(0),
            made: Cell::new(0),
            own,
        })
    }

    fn format(&self, face: Face, weight: Weight, size: u16) -> Result<IDWriteTextFormat, String> {
        if let Some(format) = self.formats.borrow().get(&(face, weight, size)) {
            return Ok(format.clone());
        }
        let (family, stretch) = family_of(face);
        // SAFETY: a live factory and collection; the strings live through the call.
        let format = unsafe {
            self.factory.CreateTextFormat(
                &HSTRING::from(family),
                &self.own.collection,
                weight_of(weight),
                DWRITE_FONT_STYLE_NORMAL,
                stretch,
                f32::from(size.max(1)),
                &HSTRING::from("en-US"),
            )
        }
        .map_err(failed("CreateTextFormat"))?;
        if face == Face::Icons {
            // SAFETY: plain calls on the format just made.
            unsafe {
                format
                    .SetTextAlignment(DWRITE_TEXT_ALIGNMENT_CENTER)
                    .map_err(failed("SetTextAlignment"))?;
                format
                    .SetParagraphAlignment(DWRITE_PARAGRAPH_ALIGNMENT_CENTER)
                    .map_err(failed("SetParagraphAlignment"))?;
            }
        }
        self.formats
            .borrow_mut()
            .insert((face, weight, size), format.clone());
        Ok(format)
    }

    pub fn icon_format(&self, size: u16) -> Result<IDWriteTextFormat, String> {
        self.format(Face::Icons, Weight::Regular, size)
    }

    fn design(&self, font: Font) -> Result<Design, String> {
        let key = (font.family, font.weight);
        if let Some(design) = self.designs.borrow().get(&key) {
            return Ok(*design);
        }
        let (family, stretch) = family_of(Face::Words(font.family));
        let weight = weight_of(font.weight);
        let design = face::design(&self.own.collection, family, weight, stretch)?;
        self.designs.borrow_mut().insert(key, design);
        Ok(design)
    }

    /// The cached layout of a text, made if needed.
    pub fn layout(&self, text: &str, shape: Shape) -> Result<Laid, String> {
        let mut hasher = DefaultHasher::new();
        text.hash(&mut hasher);
        let key = (hasher.finish(), shape);
        if let Some((laid, used)) = self.layouts.borrow_mut().get_mut(&key) {
            *used = self.frame.get();
            return Ok(laid.clone());
        }
        let format = self.format(
            Face::Words(shape.font.family),
            shape.font.weight,
            shape.font.size_px,
        )?;
        let with = layout::Ingredients {
            factory: &self.factory,
            format: &format,
            metrics: self.metrics(shape.font),
            design: self.design(shape.font)?,
        };
        let laid = layout::lay(&with, text, shape)?;
        #[cfg(feature = "extended-scripts")]
        self.use_fallback(&laid)?;
        self.made.set(self.made.get() + 1);
        self.layouts
            .borrow_mut()
            .insert(key, (laid.clone(), self.frame.get()));
        Ok(laid)
    }

    #[cfg(feature = "extended-scripts")]
    fn use_fallback(&self, laid: &Laid) -> Result<(), String> {
        use windows::core::Interface;
        use windows::Win32::Graphics::DirectWrite::IDWriteTextLayout2;
        let layout: IDWriteTextLayout2 =
            laid.layout.cast().map_err(failed("IDWriteTextLayout2"))?;
        // SAFETY: a live layout, which keeps its own reference to the fallback.
        unsafe { layout.SetFontFallback(&self.fallback) }.map_err(failed("SetFontFallback"))
    }

    /// Ends a painted frame: layouts it did not use are dropped.
    pub fn end_frame(&self) {
        let frame = self.frame.get();
        self.layouts
            .borrow_mut()
            .retain(|_, (_, used)| *used == frame);
        self.frame.set(frame + 1);
    }

    #[cfg(test)]
    pub fn cached(&self) -> usize {
        self.layouts.borrow().len()
    }

    #[cfg(test)]
    pub fn layouts_made(&self) -> usize {
        self.made.get()
    }
}

fn one_line(font: Font) -> Shape {
    Shape {
        font,
        width: UNBOUNDED,
        lines: Lines::One,
        align: Align::Start,
    }
}

impl Measure for TextEngine {
    fn width(&self, text: &str, font: Font) -> i32 {
        // Without DirectWrite there is nothing to draw either; a guess keeps layouts sane.
        self.layout(text, one_line(font)).map_or_else(
            |_| text.chars().count() as i32 * i32::from(font.size_px) / 2,
            |laid| laid.width,
        )
    }

    fn metrics(&self, font: Font) -> Metrics {
        let size = f32::from(font.size_px);
        let Ok(design) = self.design(font) else {
            return Metrics::default();
        };
        let scaled = |units: f32| (units * size / design.per_em).round() as i32;
        Metrics {
            ascent: scaled(design.ascent),
            descent: scaled(design.descent),
            cap_height: scaled(design.cap_height),
        }
    }

    fn wrapped_height(&self, text: &str, font: Font, width: i32, line_height: i32) -> i32 {
        let shape = Shape {
            width,
            lines: Lines::Wrap {
                line_height_px: u16::try_from(line_height.max(1)).unwrap_or(u16::MAX),
                max: u8::MAX,
            },
            ..one_line(font)
        };
        self.layout(text, shape)
            .map_or(line_height, |laid| laid.lines * line_height)
    }
}
