//! A layer that hides: after 3 s without movement it slides out of the window towards its nearest
//! edge in 220 ms, without transparency. While leaving it takes no clicks and no focus. It stays
//! while a slider is dragged, while the keyboard focus is inside and whenever the caller says so.

use std::time::Duration;

use fx_draw::Rect;
use fx_tokens::motion;

use crate::motion::ease;

/// Time without movement before the layer goes.
pub const IDLE: Duration = Duration::from_secs(3);

/// What keeps the layer on screen, besides movement.
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq)]
pub struct Keep {
    /// Something in it is being dragged.
    pub dragging: bool,
    /// The keyboard focus is inside it.
    pub focus_inside: bool,
    /// The app wants it, for example while there is no signal.
    pub always: bool,
}

impl Keep {
    fn any(self) -> bool {
        self.dragging || self.focus_inside || self.always
    }
}

/// The state of one hiding layer, kept by the app.
#[derive(Debug, Clone, Copy, Default, PartialEq)]
pub struct Autohide {
    idle: Duration,
    /// 0 in place, 1 out of the window.
    away: f32,
}

impl Autohide {
    /// Advances by `passed`. `moved` is whether the pointer moved or a key was pressed.
    pub fn update(&mut self, passed: Duration, moved: bool, keep: Keep, animations: bool) {
        self.idle = if moved || keep.any() {
            Duration::ZERO
        } else {
            self.idle.saturating_add(passed)
        };
        let target = if self.idle >= IDLE { 1.0 } else { 0.0 };
        if !animations {
            self.away = target;
            return;
        }
        let step = passed.as_secs_f32() * 1000.0 / motion::PANEL_MS as f32;
        self.away = if target > self.away {
            (self.away + step).min(1.0)
        } else {
            (self.away - step).max(target)
        };
    }

    /// Whether it takes clicks and focus: not once it has begun to leave.
    pub fn takes_input(&self) -> bool {
        self.away <= 0.0
    }

    /// Whether anything of it is still inside the window.
    pub fn is_visible(&self) -> bool {
        self.away < 1.0
    }

    /// When to paint again with no input: at once while moving, when the 3 s are up while in
    /// place, never once gone.
    pub fn next_wake(&self) -> Option<Duration> {
        if self.away > 0.0 && self.away < 1.0 {
            Some(Duration::from_millis(motion::FRAME_MS))
        } else if self.away <= 0.0 {
            Some(IDLE.saturating_sub(self.idle))
        } else {
            None
        }
    }

    /// Where `layer` is drawn now in a `window`.
    pub fn place(&self, layer: Rect, window: Rect) -> Rect {
        let eased = ease(self.away);
        let (left, right) = (layer.x - window.x, window.right() - layer.right());
        let (top, bottom) = (layer.y - window.y, window.bottom() - layer.bottom());
        let nearest = left.min(right).min(top).min(bottom);
        let (dx, dy) = if nearest == top {
            (0, window.y - layer.bottom())
        } else if nearest == bottom {
            (0, window.bottom() - layer.y)
        } else if nearest == left {
            (window.x - layer.right(), 0)
        } else {
            (window.right() - layer.x, 0)
        };
        let part = |d: i32| (d as f32 * eased).round() as i32;
        Rect::new(layer.x + part(dx), layer.y + part(dy), layer.w, layer.h)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    const WINDOW: Rect = Rect::new(0, 0, 1280, 720);

    fn run(h: &mut Autohide, ms: u64, moved: bool, keep: Keep, animations: bool) {
        for _ in 0..ms / 10 {
            h.update(Duration::from_millis(10), moved, keep, animations);
        }
    }

    fn moving(h: &Autohide) -> bool {
        h.is_visible() && !h.takes_input()
    }

    #[test]
    fn controls_slide_out_after_3_s() {
        let mut h = Autohide::default();
        run(&mut h, 2900, false, Keep::default(), true);
        assert!(h.takes_input());
        run(&mut h, 200, false, Keep::default(), true);
        assert!(moving(&h), "it begins to go at 3 s");
        run(&mut h, 300, false, Keep::default(), true);
        assert!(!h.is_visible(), "gone 220 ms later");
        assert_eq!(h.next_wake(), None, "and then nothing wakes the window");
    }

    #[test]
    fn once_gone_they_stay_gone() {
        let mut h = Autohide::default();
        run(&mut h, 4000, false, Keep::default(), true);
        for _ in 0..100 {
            h.update(Duration::from_millis(10), false, Keep::default(), true);
            assert!(!h.is_visible());
        }
    }

    #[test]
    fn movement_brings_them_back() {
        let mut h = Autohide::default();
        run(&mut h, 4000, false, Keep::default(), true);
        assert!(!h.is_visible());
        run(&mut h, 300, true, Keep::default(), true);
        assert!(h.takes_input());
    }

    #[test]
    fn a_drag_the_focus_or_the_app_keep_them() {
        for keep in [
            Keep {
                dragging: true,
                ..Keep::default()
            },
            Keep {
                focus_inside: true,
                ..Keep::default()
            },
            Keep {
                always: true,
                ..Keep::default()
            },
        ] {
            let mut h = Autohide::default();
            run(&mut h, 10_000, false, keep, true);
            assert!(h.takes_input(), "{keep:?}");
        }
    }

    #[test]
    fn without_animations_they_go_at_once() {
        let mut h = Autohide::default();
        run(&mut h, 3010, false, Keep::default(), false);
        assert!(!h.is_visible());
        h.update(Duration::from_millis(10), true, Keep::default(), false);
        assert!(h.takes_input(), "and come back at once");
    }

    #[test]
    fn it_leaves_towards_its_nearest_edge_and_ends_outside() {
        let mut h = Autohide::default();
        run(&mut h, 4000, false, Keep::default(), true);
        let at = |r| h.place(r, WINDOW);
        assert!(at(Rect::new(300, 600, 600, 64)).y >= WINDOW.h);
        assert!(at(Rect::new(300, 10, 600, 64)).bottom() <= 0);
        assert!(at(Rect::new(0, 300, 100, 64)).right() <= 0);
        assert!(at(Rect::new(1180, 300, 100, 64)).x >= WINDOW.w);
        let layer = Rect::new(0, 600, 300, 64);
        assert_eq!(Autohide::default().place(layer, WINDOW), layer);
    }
}
