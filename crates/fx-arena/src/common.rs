//! What several components share.

use fx_draw::{DrawList, Measure, Rect, Rgba, TextRun};
use fx_tokens::{scale, TextStyle, Theme};

/// One option of a group: its text, what it does and whether it answers.
#[derive(Debug, Clone, Copy)]
pub struct Choice<'a, T> {
    /// What it says.
    pub label: &'a str,
    /// What a press on it means to the app.
    pub target: T,
    /// Whether it can be chosen.
    pub enabled: bool,
}

/// A text in a style of the type scale, in capitals if the style asks for it.
pub fn label(list: &mut DrawList, area: Rect, text: &str, style: TextStyle, run: TextRun) {
    if style.upper {
        list.text_upper(area, text, run);
    } else {
        list.text(area, text, run);
    }
}

/// How wide a text is as [`label`] would write it. Capitals are written into the list's buffer
/// to be measured, so nothing is allocated per frame.
pub fn text_width(
    list: &mut DrawList,
    m: &dyn Measure,
    t: &Theme,
    text: &str,
    style: TextStyle,
) -> i32 {
    let font = t.font(style);
    if !style.upper {
        return m.width(text, font);
    }
    let start = list.text.len();
    for c in text.chars().flat_map(char::to_uppercase) {
        list.text.push(c);
    }
    let width = m.width(&list.text[start..], font);
    list.text.truncate(start);
    width
}

pub(crate) fn run(t: &Theme, style: TextStyle, color: Rgba) -> TextRun {
    TextRun::new(t.font(style), color)
}

/// The 4 px bar glued to the bottom edge, inside the area: the mark of what is active.
pub(crate) fn mark(list: &mut DrawList, area: Rect, t: &Theme) {
    let h = t.px(scale::STROKE_MARK);
    list.fill(
        Rect::new(area.x, area.bottom() - h, area.w, h),
        t.palette.accent_text,
    );
}

/// A square of `side` centred in `area`.
pub(crate) fn centred(area: Rect, side: i32) -> Rect {
    Rect::new(
        area.x + (area.w - side) / 2,
        area.y + (area.h - side) / 2,
        side,
        side,
    )
}
