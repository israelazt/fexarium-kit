//! What painting a page costs at 2560 × 1440 on this machine's graphics card.
//!
//! `cargo run --release -p fx-gallery --example bench_paint`

use fx_gallery::pages::{self, Ui, PAGES};
use fx_gallery::{say, shot, ICONS};
use fx_ui::draw::{Frame, Rect};
use fx_ui::tokens::Theme;

fn main() -> Result<(), String> {
    let measure = shot::painter()?;
    let theme = Theme::dark(2.0);
    let window = Rect::new(0, 0, 2560, 1440);
    for (i, page) in PAGES.iter().enumerate() {
        let mut frame = Frame::default();
        pages::build(&mut frame, &measure, &theme, &Ui::still(i), window);
        let times = fx_win::bench::time_paint(&frame.list, (2560, 1440), 600, Some(ICONS))?;
        say::line(format_args!(
            "{:<10} CPU p50 {:>6.0} p99 {:>6.0} us | GPU p50 {:>5.0} p99 {:>5.0} us | repeated p50 {:>4.1} p99 {:>4.1} us",
            page.name, times.cpu.p50, times.cpu.p99, times.gpu.p50, times.gpu.p99, times.repeated.p50, times.repeated.p99
        ));
    }
    Ok(())
}
