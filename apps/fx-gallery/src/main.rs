//! Every piece of the kit in a window, as images, or measured.
//!
//! ```text
//! fx-gallery                                   a window with the pages
//! fx-gallery --out <folder>                    one PNG per page
//! fx-gallery --idle 10                         frames painted with no input in 10 s
//! fx-gallery --startup                         time to the first frame
//! options: --theme dark|light  --scale 1.25  --palette <file>  --page <n>
//! ```
#![forbid(unsafe_code)]

mod window;

use std::path::PathBuf;
use std::process::ExitCode;

use fx_gallery::{palette_file, say, shot};
use fx_ui::tokens::Theme;

/// What was asked on the command line.
#[derive(Debug, Default)]
pub struct Options {
    out: Option<PathBuf>,
    light: bool,
    scale: Option<f32>,
    palette: Option<String>,
    page: usize,
    idle: Option<u64>,
    startup: bool,
}

fn options(mut args: impl Iterator<Item = String>) -> Result<Options, String> {
    let mut options = Options::default();
    while let Some(arg) = args.next() {
        let mut value = || args.next().ok_or(format!("{arg} needs a value"));
        match arg.as_str() {
            "--out" => options.out = Some(PathBuf::from(value()?)),
            "--theme" => options.light = value()? == "light",
            "--scale" => options.scale = Some(value()?.parse().map_err(|_| "bad --scale")?),
            "--page" => options.page = value()?.parse().map_err(|_| "bad --page")?,
            "--idle" => options.idle = Some(value()?.parse().map_err(|_| "bad --idle")?),
            "--startup" => options.startup = true,
            "--palette" => {
                let path = value()?;
                let text = std::fs::read_to_string(&path).map_err(|e| format!("{path}: {e}"))?;
                options.palette = Some(text);
            }
            other => return Err(format!("unknown option {other}")),
        }
    }
    Ok(options)
}

impl Options {
    /// The theme to draw with at a scale.
    pub fn theme(&self, light: bool, scale: f32) -> Result<Theme, String> {
        let mut theme = if light {
            Theme::light(scale)
        } else {
            Theme::dark(scale)
        };
        if let Some(text) = &self.palette {
            palette_file::apply(&mut theme.palette, text)?;
        }
        Ok(theme)
    }
}

fn run() -> Result<(), String> {
    let options = options(std::env::args().skip(1))?;
    if let Some(folder) = &options.out {
        let theme = options.theme(options.light, options.scale.unwrap_or(1.0))?;
        let written = shot::write_all(folder, &theme)?;
        say::line(format_args!("{written} pages in {}", folder.display()));
        return Ok(());
    }
    // A palette with a mistake is said before the window opens.
    options.theme(options.light, 1.0)?;
    window::run(options)
}

fn main() -> ExitCode {
    match run() {
        Ok(()) => ExitCode::SUCCESS,
        Err(error) => {
            say::error(error);
            ExitCode::FAILURE
        }
    }
}
