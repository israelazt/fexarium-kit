//! Lists at fixed positions to try a painter with: every kind of command, no text measuring.

#[cfg(test)]
use crate::Draw;
use crate::{DrawList, Family, Font, Rect, Rgba, TextRun, Weight};

const INK: Rgba = Rgba::hex(0x00F4_F8FA);
const ACCENT: Rgba = Rgba::hex(0x0000_E5A8);
const PANEL: Rgba = Rgba::hex(0x0014_2130);

/// Named lists, each inside 400 × 200 pixels. Paint them and compare with your expectations.
pub fn reference_lists() -> Vec<(&'static str, DrawList)> {
    vec![
        ("rectangles", rectangles()),
        ("text", text()),
        ("marks", marks()),
        ("layers", layers()),
    ]
}

fn rectangles() -> DrawList {
    let mut list = DrawList::default();
    list.fill(Rect::new(10, 10, 180, 80), PANEL);
    list.outline(Rect::new(200, 10, 180, 80), 2, ACCENT);
    list.fill(Rect::new(10, 100, 370, 1), INK);
    list.fill(Rect::new(10, 110, 370, 4), ACCENT.with_alpha(128));
    list
}

fn text() -> DrawList {
    let mut list = DrawList::default();
    let ui = Font::ui(20, Weight::SemiBold);
    let run = TextRun::new(ui, INK);
    list.text(Rect::new(10, 10, 380, 30), "Start, one line", run);
    list.text(Rect::new(10, 40, 380, 30), "Centred", run.center());
    list.text(Rect::new(10, 70, 380, 30), "At the end", run.end());
    list.text(
        Rect::new(10, 100, 120, 30),
        "Too long for its box, so it is cut",
        run,
    );
    let figures = TextRun::new(ui.tabular(), INK);
    list.text(Rect::new(200, 100, 180, 30), "11:18:00", figures);
    let wrapped = run.top().wrap(24, 2);
    list.text(
        Rect::new(10, 140, 200, 48),
        "Two lines of text that wrap at the edge of the box",
        wrapped,
    );
    let mono = Font {
        family: Family::Mono,
        ..ui
    };
    list.text(
        Rect::new(220, 140, 170, 30),
        "fn main()",
        TextRun::new(mono, INK),
    );
    list
}

fn marks() -> DrawList {
    let mut list = DrawList::default();
    list.disc(Rect::new(10, 10, 48, 48), ACCENT);
    list.shape(
        &[[100.0, 58.0], [124.0, 58.0], [148.0, 10.0], [124.0, 10.0]],
        INK,
    );
    // An icon glyph; a painter without an icon font draws nothing.
    list.icon(Rect::new(180, 10, 48, 48), '\u{e1b2}', 32, INK);
    list
}

fn layers() -> DrawList {
    let mut list = DrawList::default();
    list.floating().fill(Rect::new(40, 40, 120, 60), ACCENT);
    // Drawn after, but under: the upper layer is painted last.
    list.fill(Rect::new(10, 10, 120, 60), PANEL);
    list
}

/// Whether a list has a command of every kind between them all.
#[cfg(test)]
fn kinds(list: &DrawList) -> [bool; 5] {
    let mut seen = [false; 5];
    for draw in list.items() {
        let kind = match draw {
            Draw::Fill { .. } => 0,
            Draw::Text { .. } => 1,
            Draw::Icon { .. } => 2,
            Draw::Disc { .. } => 3,
            Draw::Shape { .. } => 4,
        };
        seen[kind] = true;
    }
    seen
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn together_they_use_every_command_and_both_layers() {
        let lists = reference_lists();
        let mut seen = [false; 5];
        for (_, list) in &lists {
            for (all, one) in seen.iter_mut().zip(kinds(list)) {
                *all |= one;
            }
            assert!(!list.leaves(Rect::new(0, 0, 400, 200)));
        }
        assert_eq!(seen, [true; 5]);
        assert!(lists.iter().any(|(_, l)| !l.floating.is_empty()));
    }
}
