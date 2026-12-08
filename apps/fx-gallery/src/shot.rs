//! Every page as an image.

use std::path::Path;

use fx_ui::draw::{Frame, Rect};
use fx_ui::tokens::{Mode, Theme};
use fx_win::Painter;

use crate::pages::{self, Ui};

/// The logical size of the gallery's window.
pub const SIZE: (f32, f32) = (1280.0, 800.0);

/// A painter without a window, with the software renderer: the same pixels everywhere.
pub fn painter() -> Result<Painter, String> {
    Painter::offscreen(Some(crate::ICONS))
}

/// The pixels (BGRA) of one page at the theme's scale, with their size.
pub fn render(
    painter: &mut Painter,
    theme: &Theme,
    page: usize,
) -> Result<(Vec<u8>, u32, u32), String> {
    let (width, height) = (theme.px(SIZE.0), theme.px(SIZE.1));
    let mut ui = Ui::still(page);
    ui.light = theme.mode == Mode::Light;
    let mut frame = Frame::default();
    let window = Rect::new(0, 0, width, height);
    pages::build(&mut frame, painter, theme, &ui, window);
    let (width, height) = (width.unsigned_abs(), height.unsigned_abs());
    let pixels = painter.snapshot(&frame.list, width, height, theme.palette.background)?;
    Ok((pixels, width, height))
}

/// The file name of a page's image.
pub fn file_name(page: usize, mode: Mode) -> String {
    let mode = match mode {
        Mode::Dark => "dark",
        Mode::Light => "light",
    };
    format!("{}-{mode}.png", pages::PAGES[page].slug)
}

/// Writes every page into `folder`.
pub fn write_all(folder: &Path, theme: &Theme) -> Result<usize, String> {
    std::fs::create_dir_all(folder).map_err(|e| format!("{}: {e}", folder.display()))?;
    let mut painter = painter()?;
    for page in 0..pages::PAGES.len() {
        let (pixels, width, height) = render(&mut painter, theme, page)?;
        let path = folder.join(file_name(page, theme.mode));
        fx_win::save_png(&path, &pixels, width, height)?;
    }
    Ok(pages::PAGES.len())
}
