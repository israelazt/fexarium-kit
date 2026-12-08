use super::*;
use fx_draw::testing::FakeMeasure;

const MODES: [Choice<'static, u32>; 2] = [
    Choice {
        label: "Record",
        target: 1,
        enabled: true,
    },
    Choice {
        label: "Edit",
        target: 2,
        enabled: true,
    },
];

fn header(status: &'static str) -> Header<'static, u32> {
    Header {
        logo: None,
        brand: "Example",
        links: Links::Modes(&MODES),
        active: 1,
        status,
        actions: &[],
        window: Some(WindowButtons {
            names: ["Minimise", "Maximise", "Close"],
            targets: [90, 91, 92],
            maximized: false,
        }),
        hover: None,
        focus: None,
    }
}

const STATUS: &str = "48 kHz, 24-bit, mono";

fn drawn(width: i32) -> Frame<u32> {
    let mut f = Frame::default();
    let area = Rect::new(0, 0, width, 64);
    header(STATUS).draw(&mut f, &FakeMeasure, &Theme::dark(1.0), area);
    f
}

fn panels(f: &Frame<u32>) -> Vec<Rect> {
    let panel = Theme::dark(1.0).palette.panel;
    f.list
        .fills()
        .filter(|fill| fill.1 == panel)
        .map(|fill| fill.0)
        .collect()
}

#[test]
fn only_the_name_leans() {
    let f = drawn(960);
    let leaning: Vec<(&str, u8)> = f
        .list
        .texts()
        .filter(|t| t.2.slant_deg > 0)
        .map(|t| (t.1, t.2.slant_deg))
        .collect();
    assert_eq!(leaning, [("EXAMPLE", 20)]);
}

#[test]
fn the_two_pieces_do_not_touch() {
    for width in [640, 960, 1920] {
        let f = drawn(width);
        let [left, right] = panels(&f)[..] else {
            panic!("two pieces");
        };
        assert!(left.right() < right.x, "at {width}");
        assert_eq!((left.h, right.h, right.right()), (64, 32, width));
    }
}

#[test]
fn the_active_mode_has_the_bar_and_the_heavy_weight() {
    let f = drawn(960);
    let accent = Theme::dark(1.0).palette.accent_text;
    let bar = f.list.fills().find(|fill| fill.1 == accent).unwrap().0;
    let edit = f.hits.iter().find(|h| h.target == 2).unwrap().area;
    assert_eq!((bar.x, bar.w, bar.bottom(), bar.h), (edit.x, edit.w, 64, 4));
    let weights: Vec<Weight> = f
        .list
        .texts()
        .filter(|t| t.1 == "Record" || t.1 == "Edit")
        .map(|t| t.2.font.weight)
        .collect();
    assert_eq!(weights, [Weight::SemiBold, Weight::ExtraBold]);
}

#[test]
fn the_status_is_shortened_then_goes_and_the_modes_stay() {
    let wide = drawn(960);
    let full = wide.list.find_text(STATUS).unwrap().w;
    let narrow = drawn(660);
    let cut = narrow.list.find_text(STATUS).unwrap().w;
    assert!(cut < full, "{cut} {full}");
    let tiny = drawn(560);
    assert!(tiny.list.find_text(STATUS).is_none());
    assert!(tiny.list.find_text("Record").is_some());
    assert!(tiny.list.find_text("Edit").is_some());
}

#[test]
fn it_fits_at_125_and_150_percent_without_cutting_text() {
    for scale in [1.0, 1.25, 1.5] {
        let t = Theme::dark(scale);
        let area = Rect::new(0, 0, t.px(960.0), t.px(64.0));
        let mut f: Frame<u32> = Frame::default();
        header(STATUS).draw(&mut f, &FakeMeasure, &t, area);
        assert!(!f.list.leaves(area), "at {scale}");
    }
}

#[test]
fn every_button_says_its_name_to_assistive_tech() {
    let f = drawn(960);
    let names: Vec<&str> = f.access.iter().map(|n| f.name_of(n)).collect();
    assert_eq!(names, ["Record", "Edit", "Minimise", "Maximise", "Close"]);
    assert!(f.access[1].state.current);
}
