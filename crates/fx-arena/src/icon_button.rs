//! An icon-only button at the size Windows uses (`design/system/components/IconButton`).

use fx_assets::icons;
use fx_draw::{AccessState, Frame, Measure, Rect, Role};
use fx_tokens::{scale, Theme};

use crate::{focus_outline, motion, State};

/// The buttons of a window, which only the window can carry out.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum WindowButton {
    /// Minimise.
    Minimize,
    /// Maximise.
    Maximize,
    /// Back from maximised.
    Restore,
    /// Close.
    Close,
}

impl WindowButton {
    /// Its Lucide glyph.
    pub const fn glyph(self) -> char {
        match self {
            Self::Minimize => icons::MINUS,
            Self::Maximize => icons::SQUARE,
            Self::Restore => icons::COPY,
            Self::Close => icons::X,
        }
    }
}

/// App button or window button.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum IconKind {
    /// 32 × 32 px with a glyph of the app.
    App(char),
    /// 48 × 32 px.
    Window(WindowButton),
}

/// The glyphs of the window buttons, in logical pixels: smaller than those of other controls.
const WINDOW_GLYPH: f32 = 13.6;
/// How much of the text colour washes minimise and maximise under the pointer, and while held.
const HOVER_ALPHA: u8 = 41;
const PRESSED_ALPHA: u8 = 71;

/// A button with only an icon. The accessible name is not optional.
#[derive(Debug, Clone, Copy)]
pub struct IconButton<'a, T> {
    /// What it is and which icon it has.
    pub kind: IconKind,
    /// Its name for screen readers, in the app's language.
    pub name: &'a str,
    /// What a press means to the app.
    pub target: T,
}

impl<T: Clone> IconButton<'_, T> {
    /// Its size at this scale: `(width, height)`.
    pub fn size(&self, t: &Theme) -> (i32, i32) {
        let height = t.px(scale::HEIGHT_STATUS);
        match self.kind {
            IconKind::App(_) => (height, height),
            IconKind::Window(_) => (t.px(scale::WINDOW_BUTTON_WIDTH), height),
        }
    }

    /// Draws it in `area`, normally of [`size`](Self::size).
    pub fn draw(&self, f: &mut Frame<T>, _m: &dyn Measure, t: &Theme, area: Rect, state: State) {
        let state = state.effective();
        let p = &t.palette;
        let mut ink = if state.enabled {
            p.text
        } else {
            p.text_secondary
        };
        let (glyph, size) = match self.kind {
            IconKind::App(glyph) => {
                if state.hover {
                    f.list.fill(area, p.panel2);
                    ink = motion::small_hover(ink, p.panel2, true);
                }
                (glyph, scale::ICON_SMALL)
            }
            IconKind::Window(button) => {
                if state.hover && button == WindowButton::Close {
                    f.list.fill(area, p.close_hover);
                    ink = fx_tokens::WHITE;
                } else if state.hover {
                    let alpha = if state.pressed {
                        PRESSED_ALPHA
                    } else {
                        HOVER_ALPHA
                    };
                    f.list.fill(area, p.text.with_alpha(alpha));
                }
                (button.glyph(), WINDOW_GLYPH)
            }
        };
        f.list.icon(area, glyph, t.icon(size), ink);
        if state.focused {
            focus_outline(&mut f.list, area, ink, t);
        }
        if state.enabled {
            f.hit(area, self.target.clone());
        }
        let node = AccessState {
            disabled: !state.enabled,
            ..AccessState::default()
        };
        f.announce(area, Role::Button, self.name, node);
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::testing::*;

    fn close() -> IconButton<'static, u32> {
        IconButton {
            kind: IconKind::Window(WindowButton::Close),
            name: "Close",
            target: 3,
        }
    }

    #[test]
    fn window_buttons_are_48_by_32_and_app_buttons_square() {
        assert_eq!(close().size(&dark()), (48, 32));
        let app: IconButton<'_, u32> = IconButton {
            kind: IconKind::App(fx_assets::icons::PLUS),
            name: "New",
            target: 0,
        };
        assert_eq!(app.size(&dark()), (32, 32));
    }

    #[test]
    fn close_is_red_only_under_the_pointer() {
        let area = Rect::new(0, 0, 48, 32);
        let red = dark().palette.close_hover;
        let idle = frame(|f| close().draw(f, &M, &dark(), area, State::IDLE));
        assert!(!idle.list.uses(red));
        let hover = frame(|f| close().draw(f, &M, &dark(), area, State::HOVER));
        assert!(hover.list.uses(red) && hover.list.uses(fx_tokens::WHITE));
    }

    #[test]
    fn focus_draws_an_inset_outline_in_the_text_colour() {
        let area = Rect::new(0, 0, 48, 32);
        let f = frame(|f| close().draw(f, &M, &dark(), area, State::FOCUSED));
        let ink = dark().palette.text;
        assert_eq!(f.list.fills().filter(|f| f.1 == ink).count(), 4);
        assert!(!f.list.leaves(area));
    }

    #[test]
    fn it_says_its_name_and_state_to_assistive_tech() {
        let area = Rect::new(0, 0, 48, 32);
        let f = frame(|f| close().draw(f, &M, &dark(), area, State::IDLE));
        assert_eq!(first_node(&f).0, "Close");
        assert_eq!(f.hits[0].target, 3);
    }
}
