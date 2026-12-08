//! The things that can be painted and the list that holds them.
//!
//! [`Draw`] is `Copy`: texts live in one shared buffer and polygon points in another, and each
//! item keeps its range. Refilling a cleared list allocates nothing.

use std::fmt::Write as _;
use std::ops::{Deref, DerefMut};

use crate::{Rect, Rgba};

mod style;

pub use style::{Align, Family, Font, Lines, TextRun, VAlign, Weight};

/// A range of a shared buffer of the list.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Default)]
pub struct Span {
    /// First element.
    pub start: u32,
    /// One past the last.
    pub end: u32,
}

impl Span {
    fn range(self) -> std::ops::Range<usize> {
        self.start as usize..self.end as usize
    }

    fn between(start: usize, end: usize) -> Self {
        Self {
            start: start as u32,
            end: end as u32,
        }
    }
}

/// One thing to paint.
#[derive(Debug, Clone, Copy, PartialEq)]
pub enum Draw {
    /// A filled rectangle.
    Fill {
        /// Where.
        area: Rect,
        /// Its colour.
        color: Rgba,
    },
    /// A piece of text; read it with [`DrawList::str`].
    Text {
        /// The area it is placed in.
        area: Rect,
        /// Its range in the text buffer.
        span: Span,
        /// How it is set.
        run: TextRun,
    },
    /// A glyph of the icon font, centred in `area`.
    Icon {
        /// Where.
        area: Rect,
        /// The code point in the icon font.
        glyph: char,
        /// Its size.
        size_px: u16,
        /// Its colour.
        color: Rgba,
    },
    /// A circle that fits in `area`.
    Disc {
        /// Where.
        area: Rect,
        /// Its colour.
        color: Rgba,
    },
    /// A filled polygon. Only the brand uses it; read its points with [`DrawList::shape_points`].
    Shape {
        /// Its range in the point buffer.
        span: Span,
        /// Its colour.
        color: Rgba,
    },
}

/// What to paint, in order: first `base`, then `floating` over everything (menus, toasts).
#[derive(Debug, Default)]
pub struct DrawList {
    /// The lower layer.
    pub base: Vec<Draw>,
    /// The upper layer.
    pub floating: Vec<Draw>,
    /// Every text of both layers.
    pub text: String,
    /// The points of every polygon, in absolute pixels.
    pub points: Vec<[f32; 2]>,
    upper: bool,
}

impl PartialEq for DrawList {
    fn eq(&self, other: &Self) -> bool {
        self.base == other.base
            && self.floating == other.floating
            && self.text == other.text
            && self.points == other.points
    }
}

impl Clone for DrawList {
    fn clone(&self) -> Self {
        let mut copy = Self::default();
        copy.clone_from(self);
        copy
    }

    /// Keeps the capacity of `self`: copying a frame of the same size allocates nothing.
    fn clone_from(&mut self, source: &Self) {
        self.base.clone_from(&source.base);
        self.floating.clone_from(&source.floating);
        self.text.clone_from(&source.text);
        self.points.clone_from(&source.points);
        self.upper = source.upper;
    }
}

impl DrawList {
    /// Empties the list and keeps its capacity.
    pub fn clear(&mut self) {
        self.base.clear();
        self.floating.clear();
        self.text.clear();
        self.points.clear();
        self.upper = false;
    }

    /// A view that writes into the upper layer.
    pub fn floating(&mut self) -> Floating<'_> {
        let was = std::mem::replace(&mut self.upper, true);
        Floating { list: self, was }
    }

    /// Chooses the layer written from now on and returns the one before.
    pub(crate) fn set_upper(&mut self, upper: bool) -> bool {
        std::mem::replace(&mut self.upper, upper)
    }

    /// Whether the upper layer is being written.
    pub(crate) fn is_upper(&self) -> bool {
        self.upper
    }

    /// The text of a range.
    pub fn str(&self, span: Span) -> &str {
        self.text.get(span.range()).unwrap_or("")
    }

    /// The points of a range.
    pub fn shape_points(&self, span: Span) -> &[[f32; 2]] {
        self.points.get(span.range()).unwrap_or(&[])
    }

    /// Every item in paint order.
    pub fn items(&self) -> impl Iterator<Item = &Draw> {
        self.base.iter().chain(&self.floating)
    }

    /// A filled rectangle; nothing if it covers no pixel.
    pub fn fill(&mut self, area: Rect, color: Rgba) {
        if !area.is_empty() {
            self.push(Draw::Fill { area, color });
        }
    }

    /// A border of `thickness` inside `area`.
    pub fn outline(&mut self, area: Rect, thickness: i32, color: Rgba) {
        let t = thickness.min(area.w / 2).min(area.h / 2);
        if t <= 0 {
            return;
        }
        let sides = Rect::new(area.x, area.y + t, t, area.h - 2 * t);
        self.fill(Rect::new(area.x, area.y, area.w, t), color);
        self.fill(Rect::new(area.x, area.bottom() - t, area.w, t), color);
        self.fill(sides, color);
        self.fill(
            Rect {
                x: area.right() - t,
                ..sides
            },
            color,
        );
    }

    /// A text; nothing if it is empty or has no room.
    pub fn text(&mut self, area: Rect, text: &str, run: TextRun) {
        if !text.is_empty() && !area.is_empty() {
            let start = self.text.len();
            self.text.push_str(text);
            self.push_text(area, start, run);
        }
    }

    /// The same in capitals, written straight into the buffer.
    pub fn text_upper(&mut self, area: Rect, text: &str, run: TextRun) {
        if !text.is_empty() && !area.is_empty() {
            let start = self.text.len();
            for c in text.chars().flat_map(char::to_uppercase) {
                self.text.push(c);
            }
            self.push_text(area, start, run);
        }
    }

    /// A formatted value (a number, a time) written straight into the buffer.
    pub fn text_args(&mut self, area: Rect, args: std::fmt::Arguments<'_>, run: TextRun) {
        if area.is_empty() {
            return;
        }
        let start = self.text.len();
        // Writing into a String cannot fail.
        let _ = self.text.write_fmt(args);
        if self.text.len() > start {
            self.push_text(area, start, run);
        }
    }

    /// Keeps a string in the text buffer (an accessible name) and returns its range.
    pub fn store(&mut self, text: &str) -> Span {
        let start = self.text.len();
        self.text.push_str(text);
        Span::between(start, self.text.len())
    }

    /// An icon centred in `area`.
    pub fn icon(&mut self, area: Rect, glyph: char, size_px: u16, color: Rgba) {
        if !area.is_empty() {
            self.push(Draw::Icon {
                area,
                glyph,
                size_px,
                color,
            });
        }
    }

    /// A circle that fits in `area`.
    pub fn disc(&mut self, area: Rect, color: Rgba) {
        if !area.is_empty() {
            self.push(Draw::Disc { area, color });
        }
    }

    /// A filled polygon; nothing with fewer than three points.
    pub fn shape(&mut self, points: &[[f32; 2]], color: Rgba) {
        self.shape_from(points.iter().copied(), color);
    }

    /// The same from an iterator, so points can be transformed without a temporary list.
    pub fn shape_from(&mut self, points: impl Iterator<Item = [f32; 2]>, color: Rgba) {
        let start = self.points.len();
        self.points.extend(points);
        if self.points.len() - start < 3 {
            self.points.truncate(start);
            return;
        }
        let span = Span::between(start, self.points.len());
        self.push(Draw::Shape { span, color });
    }

    fn push_text(&mut self, area: Rect, start: usize, run: TextRun) {
        let span = Span::between(start, self.text.len());
        self.push(Draw::Text { area, span, run });
    }

    fn push(&mut self, item: Draw) {
        if self.upper {
            self.floating.push(item);
        } else {
            self.base.push(item);
        }
    }
}

/// Writes into the upper layer while it lives. See [`DrawList::floating`].
pub struct Floating<'a> {
    list: &'a mut DrawList,
    was: bool,
}

impl Deref for Floating<'_> {
    type Target = DrawList;
    fn deref(&self) -> &DrawList {
        self.list
    }
}

impl DerefMut for Floating<'_> {
    fn deref_mut(&mut self) -> &mut DrawList {
        self.list
    }
}

impl Drop for Floating<'_> {
    fn drop(&mut self) {
        self.list.upper = self.was;
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    const C: Rgba = Rgba::hex(0x11_22_33);

    fn run() -> TextRun {
        TextRun::new(Font::ui(16, Weight::Medium), C)
    }

    #[test]
    fn an_empty_area_draws_nothing() {
        let mut list = DrawList::default();
        list.fill(Rect::new(0, 0, 0, 5), C);
        list.text(Rect::new(0, 0, 5, 5), "", run());
        list.text(Rect::new(0, 0, 0, 5), "a", run());
        list.icon(Rect::default(), 'x', 16, C);
        assert_eq!(list.items().count(), 0);
    }

    #[test]
    fn floating_is_painted_after_the_base() {
        let mut list = DrawList::default();
        let r = Rect::new(0, 0, 4, 4);
        list.floating().disc(r, C);
        list.fill(r, C);
        let items: Vec<_> = list.items().collect();
        assert!(matches!(items[..], [Draw::Fill { .. }, Draw::Disc { .. }]));
        assert_eq!((list.base.len(), list.floating.len()), (1, 1));
    }

    #[test]
    fn a_text_is_read_back_from_its_range() {
        let mut list = DrawList::default();
        list.text_upper(Rect::new(0, 0, 9, 9), "toma ñ", run());
        list.text_args(Rect::new(0, 0, 9, 9), format_args!("{}%", 42), run());
        let read: Vec<&str> = list.texts().map(|t| t.1).collect();
        assert_eq!(read, ["TOMA Ñ", "42%"]);
    }

    #[test]
    fn a_shape_keeps_its_points_in_the_shared_buffer() {
        let mut list = DrawList::default();
        list.shape(&[[0.0, 0.0], [4.0, 0.0]], C);
        assert!(list.points.is_empty() && list.base.is_empty());
        list.shape(&[[0.0, 0.0], [4.0, 0.0], [4.0, 4.0]], C);
        let Some(Draw::Shape { span, .. }) = list.base.first() else {
            panic!("no shape");
        };
        assert_eq!(list.shape_points(*span).len(), 3);
    }

    #[test]
    fn draw_is_still_copy() {
        const fn copy<T: Copy>() {}
        copy::<Draw>();
    }

    #[test]
    fn refilling_a_cleared_list_does_not_grow_it() {
        let mut list = DrawList::default();
        list.text(Rect::new(0, 0, 9, 9), "hello", run());
        let before = (list.base.as_ptr(), list.base.capacity(), list.text.as_ptr());
        list.clear();
        list.text(Rect::new(0, 0, 9, 9), "hello", run());
        assert_eq!(
            (list.base.as_ptr(), list.base.capacity(), list.text.as_ptr()),
            before
        );
    }
}
