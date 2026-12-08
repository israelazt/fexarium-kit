//! One frame: what is painted, what can be pressed, what assistive technology is told, and when
//! to paint again if nothing happens.

use std::time::Duration;

use crate::{DrawList, Hit, Rect, Span};

/// What a control is, for screen readers.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Role {
    /// Does something when pressed.
    Button,
    /// Has two states.
    Toggle,
    /// One choice of a group.
    Option,
    /// A group of choices.
    Group,
    /// A value in a range.
    Slider,
    /// Text can be typed in it.
    TextField,
    /// A row of a list.
    ListItem,
    /// A polite notice.
    Status,
    /// An urgent notice.
    Alert,
}

/// The state of a control, for screen readers.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub struct AccessState {
    /// Chosen among several.
    pub selected: bool,
    /// Held on.
    pub pressed: bool,
    /// Does not answer.
    pub disabled: bool,
    /// The one being looked at.
    pub current: bool,
    /// The value of a slider or a meter, in percent.
    pub value: Option<i32>,
}

/// What assistive technology is told about one piece.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Access {
    /// Where it is.
    pub area: Rect,
    /// What it is.
    pub role: Role,
    /// Its name, as a range of the list's text buffer.
    pub name: Span,
    /// Its state.
    pub state: AccessState,
}

/// What a view builds. Reuse it: [`Frame::clear`] keeps the capacity.
#[derive(Debug, Clone, PartialEq)]
pub struct Frame<T> {
    /// What to paint.
    pub list: DrawList,
    /// What can be pressed.
    pub hits: Vec<Hit<T>>,
    /// What assistive technology is told.
    pub access: Vec<Access>,
    /// When to build the next frame if there is no input: `None` means never.
    pub next_wake: Option<Duration>,
}

impl<T> Default for Frame<T> {
    fn default() -> Self {
        Self {
            list: DrawList::default(),
            hits: Vec::new(),
            access: Vec::new(),
            next_wake: None,
        }
    }
}

impl<T> Frame<T> {
    /// Empties it and keeps the capacity.
    pub fn clear(&mut self) {
        self.list.clear();
        self.hits.clear();
        self.access.clear();
        self.next_wake = None;
    }

    /// Something animates: paint again in `after` at the latest.
    pub fn wake_at_earliest(&mut self, after: Duration) {
        self.next_wake = Some(self.next_wake.map_or(after, |now| now.min(after)));
    }

    /// Records a clickable area.
    pub fn hit(&mut self, area: Rect, target: T) {
        if !area.is_empty() {
            self.hits.push(Hit { area, target });
        }
    }

    /// Records an accessibility node.
    pub fn announce(&mut self, area: Rect, role: Role, name: &str, state: AccessState) {
        let name = self.list.store(name);
        self.access.push(Access {
            area,
            role,
            name,
            state,
        });
    }

    /// The name of a node.
    pub fn name_of(&self, node: &Access) -> &str {
        self.list.str(node.name)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_earliest_wake_wins() {
        let mut frame: Frame<()> = Frame::default();
        frame.wake_at_earliest(Duration::from_millis(100));
        frame.wake_at_earliest(Duration::from_millis(500));
        frame.wake_at_earliest(Duration::from_millis(16));
        assert_eq!(frame.next_wake, Some(Duration::from_millis(16)));
        frame.clear();
        assert_eq!(frame.next_wake, None);
    }

    #[test]
    fn an_accessible_name_is_read_back() {
        let mut frame: Frame<()> = Frame::default();
        let area = Rect::new(0, 0, 1, 1);
        frame.announce(area, Role::Button, "Close", AccessState::default());
        assert_eq!(frame.name_of(&frame.access[0]), "Close");
    }
}
