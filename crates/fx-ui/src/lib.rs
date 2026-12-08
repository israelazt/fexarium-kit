//! Fexarium Kit, the portable half: what an app's interface crate depends on.
//!
//! A frame is data. Components write into a [`Frame`](draw::Frame) what to paint, what can be
//! pressed and what to tell assistive technology; a painter (`fx-win` on Windows) turns the
//! [`DrawList`](draw::DrawList) into pixels.
//!
//! ```
//! use fx_ui::arena::{ActionIcon, PrimaryAction, State};
//! use fx_ui::draw::{Frame, Measure, Rect};
//! use fx_ui::tokens::Theme;
//!
//! fn view(frame: &mut Frame<&'static str>, measure: &dyn Measure, area: Rect) {
//!     let theme = Theme::dark(1.0);
//!     let save = PrimaryAction {
//!         title: "Save",
//!         hint: Some("Ctrl+S"),
//!         icon: ActionIcon::None,
//!         recording: false,
//!         target: "save",
//!     };
//!     save.draw(frame, measure, &theme, area, State::IDLE);
//! }
//! ```
#![forbid(unsafe_code)]
#![deny(missing_docs)]

/// The components.
pub use fx_arena as arena;
/// Fonts and icon code points.
pub use fx_assets as assets;
/// The draw contract: rectangles, colours, the draw list and the frame.
pub use fx_draw as draw;
/// The window frame: header, status bar, side panel and footer.
pub use fx_shell as shell;
/// Palettes, sizes, type scale and motion.
pub use fx_tokens as tokens;
