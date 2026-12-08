//! The contract of painting, checked on the software renderer.

use fx_draw::{Font, TextRun, Weight};
use fx_draw::{Measure, Rect, Rgba};

use super::*;

const BLACK: Rgba = Rgba::hex(0x00_00_00);
const WHITE: Rgba = Rgba::hex(0xFF_FF_FF);
const RED: Rgba = Rgba::hex(0x00FF_0000);
const SIZE: u32 = 200;
const F: Font = Font::ui(48, Weight::ExtraBold);

fn painter() -> Painter {
    Painter::offscreen(None).unwrap()
}

/// RGB of a pixel of a snapshot.
fn at(pixels: &[u8], x: i32, y: i32) -> (u8, u8, u8) {
    let i = (y as usize * SIZE as usize + x as usize) * 4;
    (pixels[i + 2], pixels[i + 1], pixels[i])
}

/// The box of everything that is not black: `(left, top, right, bottom)`, right and bottom
/// exclusive.
fn ink(pixels: &[u8]) -> (i32, i32, i32, i32) {
    let mut found = (i32::MAX, i32::MAX, i32::MIN, i32::MIN);
    for y in 0..SIZE as i32 {
        for x in 0..SIZE as i32 {
            // Half of the ink or more, so antialiasing does not widen the box.
            if at(pixels, x, y).0 > 127 {
                found = (
                    found.0.min(x),
                    found.1.min(y),
                    found.2.max(x + 1),
                    found.3.max(y + 1),
                );
            }
        }
    }
    found
}

fn shot(painter: &mut Painter, list: &DrawList) -> Vec<u8> {
    painter.snapshot(list, SIZE, SIZE, BLACK).unwrap()
}

#[test]
fn a_fill_paints_exactly_its_pixels() {
    let mut list = DrawList::default();
    list.fill(Rect::new(10, 20, 30, 40), RED);
    let pixels = shot(&mut painter(), &list);
    assert_eq!(at(&pixels, 10, 20), (255, 0, 0));
    assert_eq!(at(&pixels, 39, 59), (255, 0, 0));
    assert_eq!(at(&pixels, 40, 20), (0, 0, 0));
    assert_eq!(at(&pixels, 9, 20), (0, 0, 0));
}

#[test]
fn a_cut_text_does_not_leave_its_area() {
    let area = Rect::new(20, 20, 90, 70);
    let mut list = DrawList::default();
    list.text(area, "WWWWWWWWWWWWWWWWWWWW", TextRun::new(F, WHITE));
    let (left, _, right, _) = ink(&shot(&mut painter(), &list));
    assert!(left >= area.x && right <= area.right(), "{left}..{right}");
    assert!(right > area.x + area.w / 2, "something was drawn");
}

#[test]
fn floating_covers_the_base() {
    let mut list = DrawList::default();
    let area = Rect::new(0, 0, 20, 20);
    list.floating().fill(area, RED);
    list.fill(area, WHITE);
    assert_eq!(at(&shot(&mut painter(), &list), 5, 5), (255, 0, 0));
}

#[test]
fn the_baseline_is_where_the_contract_says() {
    let mut painter = painter();
    let area = Rect::new(20, 40, 100, 80);
    let mut list = DrawList::default();
    list.text(area, "H", TextRun::new(F, WHITE).top());
    let (_, top, _, bottom) = ink(&shot(&mut painter, &list));
    let metrics = painter.metrics(F);
    assert!((bottom - (area.y + metrics.ascent)).abs() <= 1, "{bottom}");
    assert!((bottom - top - metrics.cap_height).abs() <= 1, "{top}");
}

#[test]
fn a_centred_capital_is_centred() {
    let area = Rect::new(20, 40, 100, 96);
    let mut list = DrawList::default();
    list.text(area, "H", TextRun::new(F, WHITE));
    let (_, top, _, bottom) = ink(&shot(&mut painter(), &list));
    let (above, below) = (top - area.y, area.bottom() - bottom);
    assert!((above - below).abs() <= 1, "{above} above, {below} below");
}

#[test]
fn tabular_figures_have_the_same_width() {
    let painter = painter();
    let plain = Font::ui(48, Weight::Bold);
    assert_ne!(painter.width("111", plain), painter.width("888", plain));
    let tabular = plain.tabular();
    let (ones, eights) = (painter.width("111", tabular), painter.width("888", tabular));
    assert!((ones - eights).abs() <= 1, "{ones} and {eights}");
}

#[test]
fn letter_spacing_widens_a_text() {
    let painter = painter();
    let spaced = Font { tracking: 100, ..F };
    let more = painter.width("ABCD", spaced) - painter.width("ABCD", F);
    assert!((more - 19).abs() <= 2, "4 letters of 4.8 px each: {more}");
}

#[test]
fn a_wrapped_text_stops_at_its_last_line() {
    let area = Rect::new(10, 10, 120, 40);
    let font = Font::ui(16, Weight::SemiBold);
    let mut list = DrawList::default();
    let text = "one two three four five six seven eight nine ten eleven twelve thirteen \
                fourteen fifteen sixteen seventeen eighteen nineteen twenty";
    list.text(area, text, TextRun::new(font, WHITE).top().wrap(20, 2));
    let mut painter = painter();
    let (left, top, right, bottom) = ink(&shot(&mut painter, &list));
    assert!(bottom <= area.y + 40 + 4, "two lines of 20: {bottom}");
    assert!(bottom - top > 20, "it did wrap");
    assert!(left >= area.x && right <= area.right());
    assert!(painter.wrapped_height(text, font, 120, 20) > 40);
}

#[test]
fn a_shape_is_filled_inside_its_points() {
    let mut list = DrawList::default();
    list.shape(&[[0.0, 100.0], [50.0, 0.0], [100.0, 100.0]], RED);
    let pixels = shot(&mut painter(), &list);
    assert_eq!(at(&pixels, 50, 70), (255, 0, 0));
    assert_eq!(at(&pixels, 5, 5), (0, 0, 0));
}

#[test]
fn the_same_list_painted_twice_gives_the_same_pixels() {
    let mut list = DrawList::default();
    list.text(
        Rect::new(0, 0, 200, 60),
        "Arena 123",
        TextRun::new(F, WHITE),
    );
    list.disc(Rect::new(10, 100, 40, 40), RED);
    let mut painter = painter();
    let (a, b) = (shot(&mut painter, &list), shot(&mut painter, &list));
    assert_eq!(crate::compare(&a, &b), crate::Diff::default());
}

#[test]
fn the_same_list_twice_is_skipped() {
    let mut painter = painter();
    let target = crate::device::render_texture(&painter.device, 64, 64).unwrap();
    let mut list = DrawList::default();
    list.fill(Rect::new(0, 0, 8, 8), RED);
    let clear = Some(BLACK);
    assert_eq!(
        painter.paint(&list, &target, clear).unwrap(),
        Painted::Drawn
    );
    assert_eq!(
        painter.paint(&list, &target, clear).unwrap(),
        Painted::Skipped
    );
    painter.invalidate();
    assert_eq!(
        painter.paint(&list, &target, clear).unwrap(),
        Painted::Drawn
    );
    list.fill(Rect::new(8, 8, 8, 8), RED);
    assert_eq!(
        painter.paint(&list, &target, clear).unwrap(),
        Painted::Drawn
    );
}

#[test]
fn measuring_the_same_text_twice_asks_directwrite_once() {
    let painter = painter();
    let first = painter.width("hello", F);
    assert_eq!(painter.width("hello", F), first);
    assert_eq!(painter.text.layouts_made(), 1);
}

#[test]
fn texts_not_drawn_in_a_frame_leave_the_cache() {
    let mut painter = painter();
    let mut list = DrawList::default();
    list.text(Rect::new(0, 0, 200, 60), "stays", TextRun::new(F, WHITE));
    list.text(Rect::new(0, 60, 200, 60), "goes", TextRun::new(F, WHITE));
    let _ = shot(&mut painter, &list);
    assert_eq!(painter.text.cached(), 2);
    list.clear();
    list.text(Rect::new(0, 0, 200, 60), "stays", TextRun::new(F, WHITE));
    let _ = shot(&mut painter, &list);
    assert_eq!(painter.text.cached(), 1);
}

#[cfg(feature = "extended-scripts")]
#[test]
fn greek_and_cyrillic_are_drawn() {
    let mut list = DrawList::default();
    list.text(Rect::new(0, 0, 200, 80), "Ωλ Жд", TextRun::new(F, WHITE));
    let (left, _, right, _) = ink(&shot(&mut painter(), &list));
    assert!(right > left);
}
