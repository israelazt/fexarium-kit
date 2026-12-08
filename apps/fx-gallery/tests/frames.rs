//! D14: building a frame that did not change allocates nothing.

use fx_gallery::pages::{self, Ui, PAGES};
use fx_gallery::shot;
use fx_ui::draw::{Frame, Rect};
use fx_ui::tokens::Theme;
use fx_win::testing::{allocations_during, CountingAlloc};

#[global_allocator]
static ALLOCATOR: CountingAlloc = CountingAlloc;

#[test]
fn an_unchanged_frame_allocates_nothing() {
    let painter = shot::painter().expect("a software painter");
    let theme = Theme::dark(1.0);
    let window = Rect::new(0, 0, 1280, 800);
    let mut frame = Frame::default();
    for (i, page) in PAGES.iter().enumerate() {
        let mut ui = Ui::still(i);
        ui.select_open = true;
        ui.toast = true;
        let build = |frame: &mut Frame<u32>| {
            frame.clear();
            pages::build(frame, &painter, &theme, &ui, window);
        };
        // The first builds size the buffers and fill the measuring caches.
        build(&mut frame);
        build(&mut frame);
        let allocated = allocations_during(|| build(&mut frame));
        assert_eq!(allocated, 0, "page {}", page.name);
    }
}
