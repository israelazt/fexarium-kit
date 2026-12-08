//! A supporting action next to the primary one (`design/system/components/SecondaryButton`).

use fx_draw::{AccessState, Frame, Measure, Rect, Role, Weight};
use fx_tokens::{scale, Theme, DATA, TITLE};

use crate::two_lines::{self, TwoLines};
use crate::{focus_outline, motion, State};

/// Where the button lives.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub enum ButtonSize {
    /// 6rem, in a footer, on `panel`.
    #[default]
    Large,
    /// 4rem, inside a panel, on `panel2`.
    Medium,
}

/// A secondary action.
#[derive(Debug, Clone, Copy)]
pub struct SecondaryButton<'a, T> {
    /// What it does, in capitals.
    pub title: &'a str,
    /// A hint under it.
    pub hint: Option<&'a str>,
    /// A Lucide glyph at the left.
    pub icon: Option<char>,
    /// Large or medium.
    pub size: ButtonSize,
    /// What a press means to the app.
    pub target: T,
}

impl<T: Clone> SecondaryButton<'_, T> {
    /// Draws it in `area`.
    pub fn draw(&self, f: &mut Frame<T>, m: &dyn Measure, t: &Theme, area: Rect, state: State) {
        let state = state.effective();
        let area = area.down(motion::lift(f, t, state));
        let p = &t.palette;
        let (back, style, icon) = match self.size {
            ButtonSize::Large => (p.panel, TITLE, scale::ICON_LARGE),
            ButtonSize::Medium => (p.panel2, TITLE.sized(20, Weight::ExtraBold), scale::ICON),
        };
        let ink = if state.enabled {
            p.text
        } else {
            p.text_secondary
        };
        f.list.fill(area, back);
        let what = TwoLines {
            primary: (self.title, style, ink),
            secondary: self.hint.map(|hint| (hint, DATA, p.text_secondary)),
            secondary_lines: 1,
            icon: self.icon.map(|g| (g, icon, ink)),
        };
        let inner = area.inset_x(t.px(scale::SPACE_2));
        two_lines::draw(&mut f.list, m, t, inner, &what);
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
        f.announce(area, Role::Button, self.title, node);
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::testing::*;

    fn button(title: &str) -> SecondaryButton<'_, u32> {
        SecondaryButton {
            title,
            hint: Some("Last 30 s"),
            icon: Some(fx_assets::icons::DOWNLOAD),
            size: ButtonSize::Large,
            target: 1,
        }
    }

    #[test]
    fn the_secondary_button_is_a_panel() {
        let area = Rect::new(0, 4, 320, 96);
        let f = frame(|f| button("Export").draw(f, &M, &dark(), area, State::IDLE));
        assert!(f.list.uses(dark().palette.panel));
        assert!(!f.list.uses(dark().palette.accent));
    }

    #[test]
    fn focus_draws_an_inset_outline_in_the_text_colour() {
        let area = Rect::new(0, 4, 320, 96);
        let f = frame(|f| button("Export").draw(f, &M, &dark(), area, State::FOCUSED));
        let ink = dark().palette.text;
        assert_eq!(f.list.fills().filter(|f| f.1 == ink).count(), 4);
    }

    #[test]
    fn it_fits_at_125_and_150_percent_without_cutting_text() {
        fits_at_every_scale(20.0, 6.0, |f, t, area| {
            button("Export").draw(f, &M, t, area, State::IDLE);
        });
    }

    #[test]
    fn a_long_label_is_shortened_not_overflowed() {
        fits_at_every_scale(12.0, 6.0, |f, t, area| {
            button(LONG).draw(f, &M, t, area, State::IDLE);
        });
    }

    #[test]
    fn it_says_its_name_and_state_to_assistive_tech() {
        let area = Rect::new(0, 0, 320, 96);
        let f = frame(|f| button("Export").draw(f, &M, &dark(), area, State::DISABLED));
        let (name, _, state) = first_node(&f);
        assert_eq!((name, state.disabled), ("Export", true));
        assert!(f.hits.is_empty());
    }
}
