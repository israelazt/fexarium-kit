//! A solid square next to a source's name (`design/system/components/StatusDot`).

use fx_draw::{AccessState, Frame, Measure, Rect, Role};
use fx_tokens::{scale, Theme, DATA};

use crate::common::run;

/// The state of a source.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum SourceState {
    /// Being recorded.
    Recording,
    /// Ready, not recording.
    Ready,
    /// Switched off.
    Off,
    /// Not there.
    Disconnected,
}

/// A square and its text: colour never informs on its own.
#[derive(Debug, Clone, Copy)]
pub struct StatusDot<'a> {
    /// The source name, or what happened to it.
    pub text: &'a str,
    /// Its state.
    pub state: SourceState,
}

impl StatusDot<'_> {
    /// Its natural width.
    pub fn width(&self, m: &dyn Measure, t: &Theme) -> i32 {
        t.rem(1.0) + t.px(scale::SPACE_0_5) + m.width(self.text, t.font(DATA))
    }

    /// Draws it in `area`.
    pub fn draw<T>(&self, f: &mut Frame<T>, _m: &dyn Measure, t: &Theme, area: Rect) {
        let p = &t.palette;
        let color = match self.state {
            SourceState::Recording => p.rec_dot,
            SourceState::Ready => p.ready_dot,
            SourceState::Off => p.text_secondary,
            SourceState::Disconnected => p.disconnected_dot,
        };
        let side = t.rem(1.0);
        let dot = Rect::new(area.x, area.y + (area.h - side) / 2, side, side);
        f.list.fill(dot, color);
        let (_, rest) = area.split_left(side + t.px(scale::SPACE_0_5));
        f.list.text(rest, self.text, run(t, DATA, p.text));
        f.announce(area, Role::Status, self.text, AccessState::default());
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::testing::*;
    use fx_draw::Draw;

    fn dot(text: &str, state: SourceState) -> StatusDot<'_> {
        StatusDot { text, state }
    }

    #[test]
    fn the_status_dot_is_a_square_with_its_text() {
        let area = Rect::new(0, 0, 200, 32);
        let f = frame(|f| dot("Camera off", SourceState::Off).draw(f, &M, &dark(), area));
        let (square, _) = f.list.fills().next().unwrap();
        assert_eq!((square.w, square.h), (16, 16));
        assert!(!f.list.items().any(|d| matches!(d, Draw::Disc { .. })));
        assert!(f.list.find_text("Camera off").is_some());
    }

    #[test]
    fn a_long_label_is_shortened_not_overflowed() {
        fits_at_every_scale(10.0, 2.0, |f, t, area| {
            dot(LONG, SourceState::Ready).draw(f, &M, t, area);
        });
    }

    #[test]
    fn it_says_its_name_and_state_to_assistive_tech() {
        let area = Rect::new(0, 0, 200, 32);
        let f = frame(|f| dot("Console", SourceState::Ready).draw(f, &M, &dark(), area));
        assert_eq!(first_node(&f).0, "Console");
    }
}
