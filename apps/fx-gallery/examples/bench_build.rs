//! What building the busiest page costs.
//!
//! `cargo run --release -p fx-gallery --example bench_build`

use std::time::Instant;

use fx_gallery::pages::{self, Ui, PAGES};
use fx_gallery::{say, shot};
use fx_ui::draw::{Frame, Rect};
use fx_ui::tokens::Theme;
use fx_win::bench::Percentiles;

const ROUNDS: usize = 10_000;

fn main() -> Result<(), String> {
    let painter = shot::painter()?;
    let theme = Theme::dark(1.0);
    let window = Rect::new(0, 0, 1280, 800);
    let mut frame = Frame::default();
    for (i, page) in PAGES.iter().enumerate() {
        let ui = Ui::still(i);
        let mut samples = Vec::with_capacity(ROUNDS);
        for round in 0..=ROUNDS {
            let started = Instant::now();
            frame.clear();
            pages::build(&mut frame, &painter, &theme, &ui, window);
            if round > 0 {
                samples.push(started.elapsed().as_secs_f64() * 1e6);
            }
        }
        let times = Percentiles::of(samples);
        say::line(format_args!(
            "{:<10} {:>4} commands  p50 {:>6.1} us  p99 {:>6.1} us",
            page.name,
            frame.list.items().count(),
            times.p50,
            times.p99
        ));
    }
    Ok(())
}
