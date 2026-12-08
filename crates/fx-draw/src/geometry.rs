//! Rectangles. Layouts are functions that split them.

/// A rectangle in physical pixels.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Default)]
pub struct Rect {
    /// Left edge.
    pub x: i32,
    /// Top edge.
    pub y: i32,
    /// Width.
    pub w: i32,
    /// Height.
    pub h: i32,
}

impl Rect {
    /// A rectangle from its top left corner and size.
    pub const fn new(x: i32, y: i32, w: i32, h: i32) -> Self {
        Self { x, y, w, h }
    }

    /// The first column past it.
    pub const fn right(self) -> i32 {
        self.x + self.w
    }

    /// The first row past it.
    pub const fn bottom(self) -> i32 {
        self.y + self.h
    }

    /// Whether it covers no pixel.
    pub const fn is_empty(self) -> bool {
        self.w <= 0 || self.h <= 0
    }

    /// Whether the pixel at (`x`, `y`) is inside.
    pub const fn contains(self, x: i32, y: i32) -> bool {
        x >= self.x && x < self.right() && y >= self.y && y < self.bottom()
    }

    /// Shrunk by `d` on every side.
    pub const fn inset(self, d: i32) -> Self {
        Self::new(self.x + d, self.y + d, self.w - 2 * d, self.h - 2 * d)
    }

    /// Shrunk by `d` at the left and at the right.
    pub const fn inset_x(self, d: i32) -> Self {
        Self::new(self.x + d, self.y, self.w - 2 * d, self.h)
    }

    /// The same rectangle moved down by `dy` (up when negative).
    pub const fn down(self, dy: i32) -> Self {
        Self::new(self.x, self.y + dy, self.w, self.h)
    }

    /// The top `h` pixels and the rest. `h` is kept inside the rectangle.
    pub fn split_top(self, h: i32) -> (Self, Self) {
        let h = h.clamp(0, self.h.max(0));
        (
            Self::new(self.x, self.y, self.w, h),
            Self::new(self.x, self.y + h, self.w, self.h - h),
        )
    }

    /// The bottom `h` pixels and the rest above them: `(bottom, rest)`.
    pub fn split_bottom(self, h: i32) -> (Self, Self) {
        let h = h.clamp(0, self.h.max(0));
        (
            Self::new(self.x, self.bottom() - h, self.w, h),
            Self::new(self.x, self.y, self.w, self.h - h),
        )
    }

    /// The left `w` pixels and the rest.
    pub fn split_left(self, w: i32) -> (Self, Self) {
        let w = w.clamp(0, self.w.max(0));
        (
            Self::new(self.x, self.y, w, self.h),
            Self::new(self.x + w, self.y, self.w - w, self.h),
        )
    }

    /// The right `w` pixels and the rest at their left: `(right, rest)`.
    pub fn split_right(self, w: i32) -> (Self, Self) {
        let w = w.clamp(0, self.w.max(0));
        (
            Self::new(self.right() - w, self.y, w, self.h),
            Self::new(self.x, self.y, self.w - w, self.h),
        )
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_rectangle_knows_what_is_inside() {
        let r = Rect::new(10, 20, 30, 40);
        assert!(r.contains(10, 20) && r.contains(39, 59));
        assert!(!r.contains(40, 20) && !r.contains(10, 60));
        assert_eq!(r.inset(5), Rect::new(15, 25, 20, 30));
    }

    #[test]
    fn splitting_a_rect_leaves_no_gap_and_no_overlap() {
        let r = Rect::new(5, 7, 100, 50);
        let (top, rest) = r.split_top(12);
        assert_eq!((top.bottom(), top.h + rest.h), (rest.y, r.h));
        let (bottom, rest) = r.split_bottom(12);
        assert_eq!((rest.bottom(), bottom.bottom()), (bottom.y, r.bottom()));
        let (left, rest) = r.split_left(30);
        assert_eq!((left.right(), left.w + rest.w), (rest.x, r.w));
        let (right, rest) = r.split_right(30);
        assert_eq!((rest.right(), right.right()), (right.x, r.right()));
        assert_eq!(r.split_top(999).1.h, 0, "never past the rectangle");
    }
}
