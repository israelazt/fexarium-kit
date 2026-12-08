//! Progress in rectangular segments (`design/system/components/Progress`).

use fx_draw::{AccessState, Frame, Measure, Rect, Role};
use fx_tokens::{scale, Theme, DATA, TITLE};

use crate::common::{label, run};

const SEGMENTS: i32 = 40;

/// How far a long task is.
#[derive(Debug, Clone, Copy)]
pub struct Progress<'a> {
    /// What is being done, for screen readers.
    pub name: &'a str,
    /// From 0 to 1.
    pub fraction: f32,
    /// The real figure ("62 %").
    pub figure: &'a str,
    /// A secondary value ("1,240 of 2,000 files").
    pub detail: Option<&'a str>,
}

impl Progress<'_> {
    /// The height it needs: the segments, a gap and the figure.
    pub fn height(t: &Theme) -> i32 {
        t.rem(2.0) + t.px(scale::SPACE_1) + TITLE.line_height(t.scale)
    }

    /// Draws it in `area`.
    pub fn draw<T>(&self, f: &mut Frame<T>, m: &dyn Measure, t: &Theme, area: Rect) {
        let p = &t.palette;
        let (bar, rest) = area.split_top(t.rem(2.0));
        let gap = t.px(2.0).min(bar.w / (3 * SEGMENTS));
        let done = (self.fraction.clamp(0.0, 1.0) * SEGMENTS as f32).floor() as i32;
        let pitch = bar.w + gap;
        for i in 0..SEGMENTS {
            let x = bar.x + pitch * i / SEGMENTS;
            let next = bar.x + pitch * (i + 1) / SEGMENTS;
            let color = if i < done { p.accent_text } else { p.panel2 };
            f.list
                .fill(Rect::new(x, bar.y, next - x - gap, bar.h), color);
        }
        let under = rest.split_top(t.px(scale::SPACE_1)).1;
        let figure = TITLE.tabular();
        let width = m.width(self.figure, t.font(figure)).min(under.w);
        let (left, right) = under.split_left(width);
        label(
            &mut f.list,
            left,
            self.figure,
            figure,
            run(t, figure, p.text),
        );
        if let Some(detail) = self.detail {
            let right = right.split_left(t.px(scale::SPACE_1)).1;
            f.list.text(right, detail, run(t, DATA, p.text_secondary));
        }
        let node = AccessState {
            value: Some((self.fraction.clamp(0.0, 1.0) * 100.0).round() as i32),
            ..AccessState::default()
        };
        f.announce(area, Role::Status, self.name, node);
    }
}

/// A short queue: one small segment per item.
#[derive(Debug, Clone, Copy)]
pub struct Queue<'a> {
    /// What is queued, for screen readers.
    pub name: &'a str,
    /// Items done.
    pub done: usize,
    /// Items in all.
    pub total: usize,
}

impl Queue<'_> {
    /// Draws it from the left of `area`.
    pub fn draw<T>(&self, f: &mut Frame<T>, _m: &dyn Measure, t: &Theme, area: Rect) {
        let p = &t.palette;
        let (w, h) = (t.rem(3.0), t.rem(0.5));
        let gap = t.px(scale::SPACE_0_5);
        let mut x = area.x;
        for i in 0..self.total {
            if x + w > area.right() {
                break;
            }
            let color = match i.cmp(&self.done) {
                std::cmp::Ordering::Less => p.accent_text,
                std::cmp::Ordering::Equal => p.text,
                std::cmp::Ordering::Greater => p.panel2,
            };
            f.list
                .fill(Rect::new(x, area.y + (area.h - h) / 2, w, h), color);
            x += w + gap;
        }
        let node = AccessState {
            value: Some((self.done * 100 / self.total.max(1)) as i32),
            ..AccessState::default()
        };
        f.announce(area, Role::Status, self.name, node);
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::testing::*;

    fn progress(fraction: f32) -> Progress<'static> {
        Progress {
            name: "Indexing",
            fraction,
            figure: "62 %",
            detail: Some("1,240 of 2,000 files"),
        }
    }

    #[test]
    fn it_has_forty_segments_and_lights_the_share_done() {
        let area = Rect::new(0, 0, 640, 80);
        let f = frame(|f| progress(0.5).draw(f, &M, &dark(), area));
        let p = dark().palette;
        assert_eq!(f.list.fills().count(), 40);
        let done = f.list.fills().filter(|f| f.1 == p.accent_text).count();
        assert_eq!(done, 20);
    }

    #[test]
    fn a_queue_marks_what_is_done_current_and_pending() {
        let queue = Queue {
            name: "Review",
            done: 1,
            total: 3,
        };
        let area = Rect::new(0, 0, 320, 32);
        let f = frame(|f| queue.draw(f, &M, &dark(), area));
        let p = dark().palette;
        let colors: Vec<_> = f.list.fills().map(|f| f.1).collect();
        assert_eq!(colors, [p.accent_text, p.text, p.panel2]);
    }

    #[test]
    fn it_fits_at_125_and_150_percent_without_cutting_text() {
        fits_at_every_scale(30.0, 5.0, |f, t, area| progress(1.0).draw(f, &M, t, area));
    }

    #[test]
    fn it_says_its_name_and_state_to_assistive_tech() {
        let area = Rect::new(0, 0, 640, 80);
        let f = frame(|f| progress(0.62).draw(f, &M, &dark(), area));
        let (name, _, state) = first_node(&f);
        assert_eq!((name, state.value), ("Indexing", Some(62)));
    }
}
