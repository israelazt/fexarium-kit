//! Colours, sizes, type and the rule for two texts.

use fx_ui::arena::label;
use fx_ui::arena::two_lines::{self, TwoLines};
use fx_ui::draw::{Rect, TextRun};
use fx_ui::tokens::{
    scale, TextStyle, ACTION, BODY, BRAND, CODE, DATA, DISPLAY, ROW, TERMINAL, TITLE, TOAST,
};

use super::Canvas;

pub fn palette(c: &mut Canvas<'_>) {
    c.heading("The 26 colour tokens");
    let named = c.t.palette.named();
    for line in named.chunks(3) {
        let row = c.row(3.0);
        let columns = c.columns::<3>(row);
        for (&(name, color), spot) in line.iter().zip(columns) {
            c.f.list.fill(spot, c.t.palette.panel);
            let (swatch, rest) = spot.split_left(c.t.rem(4.0));
            c.f.list.fill(swatch, color);
            let line = c.t.px(scale::STROKE_SEPARATOR);
            c.f.list.outline(swatch, line, c.t.palette.line);
            let run = TextRun::new(c.t.font(DATA), c.t.palette.text);
            c.f.list
                .text(rest.inset_x(c.t.px(scale::SPACE_1)), name, run);
        }
    }
}

const SPACES: [(&str, f32); 8] = [
    ("space_0_35", scale::SPACE_0_35),
    ("space_0_5", scale::SPACE_0_5),
    ("space_1", scale::SPACE_1),
    ("space_2", scale::SPACE_2),
    ("space_3", scale::SPACE_3),
    ("space_4", scale::SPACE_4),
    ("space_6", scale::SPACE_6),
    ("space_8", scale::SPACE_8),
];

const HEIGHTS: [(&str, f32); 4] = [
    ("height_status", scale::HEIGHT_STATUS),
    ("height_compact", scale::HEIGHT_COMPACT),
    ("height_medium", scale::HEIGHT_MEDIUM),
    ("height_primary", scale::HEIGHT_PRIMARY),
];

pub fn sizes(c: &mut Canvas<'_>) {
    c.heading("Space");
    for (name, size) in SPACES {
        let row = c.row(1.25);
        let (text, rest) = row.split_left(c.t.rem(10.0));
        let run = TextRun::new(c.t.font(DATA), c.t.palette.text_secondary);
        c.f.list.text(text, name, run);
        let bar = Rect::new(rest.x, rest.y, c.t.px(size), rest.h);
        c.f.list.fill(bar, c.t.palette.accent_text);
    }
    c.heading("Control heights");
    let row = c.row(6.0);
    let columns = c.columns::<4>(row);
    for ((name, size), spot) in HEIGHTS.into_iter().zip(columns) {
        let spot = Rect::new(spot.x, spot.y, spot.w, c.t.px(size));
        c.f.list.fill(spot, c.t.palette.panel2);
        let run = TextRun::new(c.t.font(DATA), c.t.palette.text).center();
        c.f.list.text(spot, name, run);
    }
}

const STYLES: [(&str, TextStyle, &str); 10] = [
    ("display", DISPLAY, "00:42:07"),
    ("action", ACTION, "Record"),
    ("title", TITLE, "Recent takes"),
    ("toast", TOAST, "Take saved"),
    ("brand", BRAND, "Fexarium"),
    ("row", ROW, "Interview, second part"),
    ("body", BODY, "The quick brown fox jumps over the lazy dog"),
    ("data", DATA, "48 kHz, 24-bit, mono, 1,240 files"),
    ("code", CODE, "let frame = Frame::default();"),
    ("terminal", TERMINAL, "$ cargo test --workspace"),
];

pub fn typography(c: &mut Canvas<'_>) {
    c.heading("Type scale");
    for (name, style, sample) in STYLES {
        let height = style.line_height(c.t.scale);
        let (row, rest) = c.area.split_top(height);
        c.area = rest.split_top(c.t.px(scale::SPACE_0_5)).1;
        let (text, rest) = row.split_left(c.t.rem(7.0));
        let run = TextRun::new(c.t.font(DATA), c.t.palette.text_secondary);
        c.f.list.text(text, name, run);
        let run = TextRun::new(c.t.font(style), c.t.palette.text);
        label(&mut c.f.list, rest, sample, style, run);
    }
}

const WRAPPED: &str = "A secondary text may take two lines when what it explains needs them, \
and the block stays centred in its row without moving the icon away from it.";

pub fn text(c: &mut Canvas<'_>) {
    c.heading("0.35rem from the baseline to the capitals below");
    guides(c);
    c.heading("Cut with an ellipsis, never shrunk");
    let row = c.row(2.0);
    let run = TextRun::new(c.t.font(BODY), c.t.palette.text);
    let narrow = Rect::new(row.x, row.y, c.t.rem(22.0), row.h);
    c.f.list.fill(narrow, c.t.palette.panel);
    c.f.list.text(narrow, WRAPPED, run);
    c.heading("Tabular figures");
    for figures in ["11:11:11", "08:48:08"] {
        let row = c.row(2.5);
        let run = TextRun::new(c.t.font(TITLE.tabular()), c.t.palette.text);
        c.f.list.text(row, figures, run);
    }
    c.heading("Wrapped and other scripts");
    let row = c.row(4.0);
    let what = TwoLines {
        primary: ("Ελληνικά · Кириллица", ROW, c.t.palette.text),
        secondary: Some((WRAPPED, DATA, c.t.palette.text_secondary)),
        secondary_lines: 2,
        icon: Some((fx_ui::assets::icons::INFO, scale::ICON, c.t.palette.text)),
    };
    let narrow = Rect::new(row.x, row.y, c.t.rem(36.0), row.h);
    two_lines::draw(&mut c.f.list, c.m, c.t, narrow, &what);
}

/// A row with lines at the primary baseline and at the secondary capitals.
fn guides(c: &mut Canvas<'_>) {
    let row = c.row(8.0);
    c.f.list.fill(row, c.t.palette.panel);
    let what = TwoLines {
        primary: (
            "Typography",
            DISPLAY.sized(64, DISPLAY.weight),
            c.t.palette.text,
        ),
        secondary: Some(("Secondary text", TITLE, c.t.palette.text_secondary)),
        secondary_lines: 1,
        icon: None,
    };
    let inner = row.inset_x(c.t.px(scale::SPACE_2));
    let placed = two_lines::place(c.m, c.t, inner, &what);
    let Some(second) = placed.secondary else {
        return;
    };
    let first = c.m.metrics(c.t.font(what.primary.1));
    let below = c.m.metrics(c.t.font(TITLE));
    let baseline = placed.primary.y + first.ascent;
    let caps = second.y + below.ascent - below.cap_height;
    for y in [baseline, caps] {
        c.f.list
            .fill(Rect::new(row.x, y, row.w, 1), c.t.palette.accent_text);
    }
    two_lines::paint(&mut c.f.list, c.t, &placed, &what);
}
