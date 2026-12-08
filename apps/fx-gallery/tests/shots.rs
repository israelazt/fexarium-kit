//! The pages look as the reference images in `design/shots/`. After a change that is meant,
//! write them again: `cargo run -p fx-gallery -- --out design/shots` (and `--theme light`).

use std::path::Path;

use fx_gallery::pages::PAGES;
use fx_gallery::shot;
use fx_ui::tokens::Theme;

/// Differences this small are antialiasing, not a change.
const TOLERATED: u8 = 2;

#[test]
fn every_page_looks_like_its_reference() {
    let folder = Path::new(env!("CARGO_MANIFEST_DIR")).join("../../design/shots");
    let mut painter = shot::painter().expect("a software painter");
    let mut changed = Vec::new();
    for theme in [Theme::dark(1.0), Theme::light(1.0)] {
        for page in 0..PAGES.len() {
            let name = shot::file_name(page, theme.mode);
            let (now, width, height) = shot::render(&mut painter, &theme, page).expect(&name);
            let (then, w, h) = fx_win::load_png(&folder.join(&name)).expect(&name);
            let diff = fx_win::compare(&now, &then);
            if (w, h) != (width, height) || diff.max_delta > TOLERATED {
                changed.push(format!("{name}: {diff:?}"));
            }
        }
    }
    assert!(changed.is_empty(), "{changed:#?}");
}

#[test]
fn every_page_stays_inside_the_window_at_150_percent() {
    let mut painter = shot::painter().expect("a software painter");
    for page in 0..PAGES.len() {
        let theme = Theme::dark(1.5);
        let (_, width, height) = shot::render(&mut painter, &theme, page).expect("renders");
        assert_eq!((width, height), (1920, 1200));
    }
}
