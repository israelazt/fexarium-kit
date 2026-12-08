//! The keyboard focus.
//!
//! Every control that can take it registers in each frame, in drawing order, with its area and
//! accessible name. `F6` goes in and out; inside, the arrows move from one to the next, `Enter`
//! and `Space` press, `Esc` leaves. Over a slider, left and right change its value. Outside the
//! focus every key is left to the app.

use fx_draw::{DrawList, Rect, Rgba};
use fx_tokens::{scale, Theme};

use crate::State;

/// The outline of the keyboard focus: inside the area, in the control's own text colour.
pub fn focus_outline(list: &mut DrawList, area: Rect, color: Rgba, t: &Theme) {
    list.outline(area, t.px(scale::STROKE_FIELD), color);
}

#[derive(Debug, Clone, Copy)]
struct Entry {
    id: u32,
    area: Rect,
    name: (usize, usize),
    slider: bool,
}

/// The controls of one frame, with their names in one buffer so nothing is allocated per frame.
#[derive(Debug, Default)]
struct Registered {
    entries: Vec<Entry>,
    names: String,
}

/// The keys the focus understands.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum FocusKey {
    /// `F6`: in, or out.
    Toggle,
    /// Left arrow.
    Left,
    /// Right arrow.
    Right,
    /// Up arrow.
    Up,
    /// Down arrow.
    Down,
    /// `Enter` or `Space`.
    Press,
    /// `Esc`.
    Escape,
}

/// Who can take the focus and who has it.
#[derive(Debug, Default)]
pub struct FocusRing {
    /// The frame being drawn.
    now: Registered,
    /// The last complete frame: what the keys move through.
    last: Registered,
    active: bool,
    focused: Option<u32>,
    pressed: Option<u32>,
    adjust: Option<(u32, i32)>,
}

impl FocusRing {
    /// Starts a frame: what was registered in the one before is what the keys use.
    pub fn begin_frame(&mut self) {
        std::mem::swap(&mut self.now, &mut self.last);
        self.now.entries.clear();
        self.now.names.clear();
    }

    /// Registers a control and says how it looks: `focused` is set when it has the focus.
    pub fn state(&mut self, id: u32, area: Rect, name: &str, hover: bool, enabled: bool) -> State {
        self.register(id, area, name, false, hover, enabled)
    }

    /// Like [`state`](Self::state), for a slider: left and right change its value.
    pub fn slider(&mut self, id: u32, area: Rect, name: &str, hover: bool, enabled: bool) -> State {
        self.register(id, area, name, true, hover, enabled)
    }

    fn register(
        &mut self,
        id: u32,
        area: Rect,
        name: &str,
        slider: bool,
        hover: bool,
        enabled: bool,
    ) -> State {
        if enabled {
            let start = self.now.names.len();
            self.now.names.push_str(name);
            self.now.entries.push(Entry {
                id,
                area,
                name: (start, self.now.names.len()),
                slider,
            });
        }
        State {
            hover,
            focused: self.active && self.current() == Some(id),
            enabled,
            ..State::IDLE
        }
        .effective()
    }

    /// The chosen control if it is still there, else the first.
    fn current(&self) -> Option<u32> {
        let list = if self.last.entries.is_empty() {
            &self.now.entries
        } else {
            &self.last.entries
        };
        self.focused
            .filter(|id| list.iter().any(|e| e.id == *id))
            .or_else(|| list.first().map(|e| e.id))
    }

    /// Whether the focus is inside the interface.
    pub fn is_active(&self) -> bool {
        self.active
    }

    fn entry(&self) -> Option<&Entry> {
        let id = self.current().filter(|_| self.active)?;
        self.last.entries.iter().find(|e| e.id == id)
    }

    /// The accessible name of what has the focus.
    pub fn focused_name(&self) -> Option<&str> {
        let (start, end) = self.entry()?.name;
        self.last.names.get(start..end)
    }

    /// Where the focused control is.
    pub fn focused_area(&self) -> Option<Rect> {
        self.entry().map(|e| e.area)
    }

    /// Whether `id` was pressed with the keyboard since the last call.
    pub fn take_press(&mut self, id: u32) -> bool {
        let pressed = self.pressed == Some(id);
        if pressed {
            self.pressed = None;
        }
        pressed
    }

    /// The steps `id` was asked to move (negative: down) since the last call.
    pub fn take_adjust(&mut self, id: u32) -> i32 {
        match self.adjust {
            Some((who, steps)) if who == id => {
                self.adjust = None;
                steps
            }
            _ => 0,
        }
    }

    /// Gives a key to the focus; `true` if the focus used it. Outside the focus only `F6` is
    /// used.
    pub fn key(&mut self, key: FocusKey) -> bool {
        if key == FocusKey::Toggle {
            self.active = !self.active;
            if self.active {
                self.focused = self.last.entries.first().map(|e| e.id);
            }
            return true;
        }
        let Some(now) = self.current().filter(|_| self.active) else {
            return false;
        };
        let on_slider = self.last.entries.iter().any(|e| e.id == now && e.slider);
        match key {
            FocusKey::Escape => self.active = false,
            FocusKey::Press => self.pressed = Some(now),
            FocusKey::Left if on_slider => self.adjust = Some((now, -1)),
            FocusKey::Right if on_slider => self.adjust = Some((now, 1)),
            FocusKey::Right | FocusKey::Down => self.move_by(now, 1),
            FocusKey::Left | FocusKey::Up => self.move_by(now, -1),
            FocusKey::Toggle => {}
        }
        true
    }

    fn move_by(&mut self, now: u32, step: isize) {
        let entries = &self.last.entries;
        let at = entries.iter().position(|e| e.id == now).unwrap_or(0) as isize;
        let next = (at + step).rem_euclid(entries.len().max(1) as isize) as usize;
        self.focused = entries.get(next).map(|e| e.id);
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn at(x: i32) -> Rect {
        Rect::new(x, 0, 10, 10)
    }

    /// A ring that has drawn three controls (ids 1, 2 and 3), the second a slider.
    fn drawn() -> FocusRing {
        let mut ring = FocusRing::default();
        for _ in 0..2 {
            ring.begin_frame();
            ring.state(1, at(0), "One", false, true);
            ring.slider(2, at(20), "Two", false, true);
            ring.state(3, at(40), "Three", false, true);
        }
        ring
    }

    #[test]
    fn f6_enters_and_leaves() {
        let mut ring = drawn();
        assert!(!ring.is_active());
        assert!(ring.key(FocusKey::Toggle) && ring.is_active());
        assert!(ring.key(FocusKey::Toggle) && !ring.is_active());
    }

    #[test]
    fn arrows_move_in_drawing_order_and_wrap() {
        let mut ring = drawn();
        ring.key(FocusKey::Toggle);
        for (key, name) in [
            (FocusKey::Down, "Two"),
            (FocusKey::Down, "Three"),
            (FocusKey::Right, "One"),
            (FocusKey::Up, "Three"),
        ] {
            ring.key(key);
            assert_eq!(ring.focused_name(), Some(name));
        }
    }

    #[test]
    fn enter_and_space_press_the_focused_control() {
        let mut ring = drawn();
        ring.key(FocusKey::Toggle);
        ring.key(FocusKey::Down);
        assert!(ring.key(FocusKey::Press));
        assert!(!ring.take_press(1));
        assert!(ring.take_press(2));
        assert!(!ring.take_press(2), "once");
    }

    #[test]
    fn escape_leaves_the_focus() {
        let mut ring = drawn();
        ring.key(FocusKey::Toggle);
        assert!(ring.key(FocusKey::Escape));
        assert!(!ring.is_active());
    }

    #[test]
    fn keys_outside_the_focus_are_not_taken() {
        let mut ring = drawn();
        for key in [
            FocusKey::Left,
            FocusKey::Right,
            FocusKey::Up,
            FocusKey::Down,
            FocusKey::Press,
            FocusKey::Escape,
        ] {
            assert!(!ring.key(key), "{key:?}");
        }
        assert!(ring.focused_name().is_none());
    }

    #[test]
    fn a_focused_slider_takes_left_and_right() {
        let mut ring = drawn();
        ring.key(FocusKey::Toggle);
        ring.key(FocusKey::Down);
        assert!(ring.key(FocusKey::Left));
        assert_eq!(ring.take_adjust(2), -1);
        ring.key(FocusKey::Right);
        assert_eq!(ring.take_adjust(2), 1);
        assert_eq!(ring.take_adjust(2), 0);
        assert_eq!(ring.focused_name(), Some("Two"), "the focus did not move");
        ring.key(FocusKey::Down);
        assert_eq!(ring.focused_name(), Some("Three"));
    }

    #[test]
    fn a_control_that_goes_away_hands_the_focus_to_the_first() {
        let mut ring = drawn();
        ring.key(FocusKey::Toggle);
        ring.key(FocusKey::Left);
        assert_eq!(ring.focused_name(), Some("Three"));
        ring.begin_frame();
        ring.state(1, at(0), "One", false, true);
        ring.begin_frame();
        assert_eq!(ring.focused_name(), Some("One"));
        assert!(ring.state(1, at(0), "One", false, true).focused);
    }

    #[test]
    fn a_disabled_control_is_skipped_and_never_focused() {
        let mut ring = FocusRing::default();
        for _ in 0..2 {
            ring.begin_frame();
            ring.state(1, at(0), "One", false, false);
            ring.state(2, at(20), "Two", false, true);
        }
        ring.key(FocusKey::Toggle);
        assert_eq!(ring.focused_name(), Some("Two"));
    }
}
