//! The largest piece on screen: the one primary action (`design/system/components/PrimaryAction`).

use fx_assets::icons;
use fx_draw::{AccessState, DrawList, Frame, Measure, Rect, Role};
use fx_tokens::{scale, Theme, ACTION, DATA};

use crate::common::centred;
use crate::two_lines::{self, TwoLines};
use crate::{focus_outline, motion, State};

/// The icon of an action.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum ActionIcon {
    /// None.
    None,
    /// A Lucide glyph.
    Glyph(char),
    /// A circle filled with `rec_dot`; while recording, a square filled with white.
    Record,
}

/// A 6rem action in `accent`. Use one per screen.
#[derive(Debug, Clone, Copy)]
pub struct PrimaryAction<'a, T> {
    /// What it does, in the `action` style.
    pub title: &'a str,
    /// A hint with the shortcut.
    pub hint: Option<&'a str>,
    /// The icon at the left.
    pub icon: ActionIcon,
    /// Something is being recorded: the action stops it.
    pub recording: bool,
    /// What a press means to the app.
    pub target: T,
}

/// The inner fill of the record icon, as fractions of the icon's 24-unit grid.
const DISC: f32 = 20.0 / 24.0;
const SQUARE: f32 = 18.0 / 24.0;

impl<T: Clone> PrimaryAction<'_, T> {
    /// Draws it in `area`, which is normally `height_primary` tall.
    pub fn draw(&self, f: &mut Frame<T>, m: &dyn Measure, t: &Theme, area: Rect, state: State) {
        let state = state.effective();
        let area = area.down(motion::lift(f, t, state));
        let p = &t.palette;
        let (back, ink) = match (state.enabled, self.recording) {
            (false, _) => (p.panel2, p.text_secondary),
            (true, true) => (p.rec, fx_tokens::WHITE),
            (true, false) => (p.accent, p.on_accent),
        };
        f.list.fill(area, back);
        let glyph = match self.icon {
            ActionIcon::None => None,
            ActionIcon::Glyph(glyph) => Some(glyph),
            ActionIcon::Record if self.recording => Some(icons::SQUARE),
            ActionIcon::Record => Some(icons::CIRCLE),
        };
        let what = TwoLines {
            primary: (self.title, ACTION, ink),
            secondary: self.hint.map(|hint| (hint, DATA, ink)),
            secondary_lines: 1,
            icon: glyph.map(|g| (g, scale::ICON_LARGE, ink)),
        };
        let inner = area.inset_x(t.px(scale::SPACE_2));
        let placed = two_lines::place(m, t, inner, &what);
        if let (ActionIcon::Record, Some(icon), true) = (self.icon, placed.icon, state.enabled) {
            self.record_fill(&mut f.list, t, icon);
        }
        two_lines::paint(&mut f.list, t, &placed, &what);
        if state.focused {
            focus_outline(&mut f.list, area, ink, t);
        }
        if state.enabled {
            f.hit(area, self.target.clone());
        }
        let node = AccessState {
            disabled: !state.enabled,
            pressed: self.recording,
            ..AccessState::default()
        };
        f.announce(area, Role::Button, self.title, node);
    }

    fn record_fill(&self, list: &mut DrawList, t: &Theme, icon: Rect) {
        let side = |fraction: f32| (icon.w as f32 * fraction).round() as i32;
        if self.recording {
            list.fill(centred(icon, side(SQUARE)), fx_tokens::WHITE);
        } else {
            list.disc(centred(icon, side(DISC)), t.palette.rec_dot);
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::testing::*;
    use fx_draw::Draw;

    fn action(title: &str, recording: bool) -> PrimaryAction<'_, u32> {
        PrimaryAction {
            title,
            hint: Some("Space"),
            icon: ActionIcon::Record,
            recording,
            target: 7,
        }
    }

    fn drawn(recording: bool, state: State) -> Out {
        let area = Rect::new(0, 10, 448, 96);
        frame(|f| action("Record", recording).draw(f, &M, &dark(), area, state))
    }

    #[test]
    fn the_main_action_is_accent_with_the_ink_of_the_accent() {
        let f = drawn(false, State::IDLE);
        let p = dark().palette;
        assert!(f.list.uses(p.accent) && f.list.uses(p.on_accent));
        assert_eq!(f.hits[0].target, 7);
        assert!(f.list.find_text("RECORD").is_some(), "in capitals");
    }

    #[test]
    fn the_record_icon_turns_into_a_white_square_while_recording() {
        let rest = drawn(false, State::IDLE);
        assert!(rest
            .list
            .items()
            .any(|d| matches!(d, Draw::Disc { color, .. }
            if *color == dark().palette.rec_dot)));
        let recording = drawn(true, State::IDLE);
        assert!(!recording
            .list
            .items()
            .any(|d| matches!(d, Draw::Disc { .. })));
        assert!(recording.list.uses(dark().palette.rec));
        let squares = recording.list.fills().filter(|f| f.1 == fx_tokens::WHITE);
        assert_eq!(squares.count(), 1);
    }

    #[test]
    fn a_disabled_button_does_not_rise_or_light_up() {
        let f = drawn(
            false,
            State {
                enabled: false,
                ..State::HOVER
            },
        );
        assert!(!f.list.uses(dark().palette.accent));
        assert!(f.hits.is_empty());
        assert_eq!(f.list.fills().next().map(|f| f.0.y), Some(10));
    }

    #[test]
    fn focus_draws_an_inset_outline_in_the_text_colour() {
        let f = drawn(false, State::FOCUSED);
        let ink = dark().palette.on_accent;
        let outline = f.list.fills().filter(|f| f.1 == ink).count();
        assert_eq!(outline, 4);
        assert!(!f.list.leaves(Rect::new(0, 10, 448, 96)));
    }

    #[test]
    fn it_fits_at_125_and_150_percent_without_cutting_text() {
        fits_at_every_scale(28.0, 6.0, |f, t, area| {
            action("Record", false).draw(f, &M, t, area, State::IDLE);
        });
    }

    #[test]
    fn a_long_label_is_shortened_not_overflowed() {
        fits_at_every_scale(14.0, 6.0, |f, t, area| {
            action(LONG, false).draw(f, &M, t, area, State::IDLE);
        });
    }

    #[test]
    fn it_says_its_name_and_state_to_assistive_tech() {
        let f = drawn(true, State::IDLE);
        let (name, role, state) = first_node(&f);
        assert_eq!((name, role, state.pressed), ("Record", Role::Button, true));
    }
}
