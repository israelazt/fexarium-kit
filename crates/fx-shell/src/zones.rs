//! What a point of the window is, for an app that draws its own title bar.

use fx_arena::WindowButton;

use crate::ShellSlots;

/// An edge or corner to resize from.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Edge {
    /// Left.
    Left,
    /// Right.
    Right,
    /// Top.
    Top,
    /// Bottom.
    Bottom,
    /// Top left corner.
    TopLeft,
    /// Top right corner.
    TopRight,
    /// Bottom left corner.
    BottomLeft,
    /// Bottom right corner.
    BottomRight,
}

/// What a point of the window does.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Zone {
    /// Drags the window.
    Caption,
    /// A window button. The middle one is `Maximize` also when it restores.
    Button(WindowButton),
    /// Resizes the window. Ignore it while maximised.
    Resize(Edge),
    /// Belongs to the app.
    Content,
}

/// The zone of a point. Ask [`hit_at`](fx_draw::hit_at) first: a control of the app inside the
/// header is not a place to drag from.
pub fn hit_zone(slots: &ShellSlots, x: i32, y: i32) -> Zone {
    const BUTTONS: [WindowButton; 3] = [
        WindowButton::Minimize,
        WindowButton::Maximize,
        WindowButton::Close,
    ];
    for (area, button) in slots.buttons.iter().zip(BUTTONS) {
        if area.contains(x, y) {
            return Zone::Button(button);
        }
    }
    if !slots.window.contains(x, y) {
        return Zone::Content;
    }
    if let Some(edge) = edge_at(slots, x, y) {
        return Zone::Resize(edge);
    }
    if slots.header.contains(x, y) {
        Zone::Caption
    } else {
        Zone::Content
    }
}

fn edge_at(slots: &ShellSlots, x: i32, y: i32) -> Option<Edge> {
    let (w, border) = (slots.window, slots.resize_border);
    let (left, right) = (x < w.x + border, x >= w.right() - border);
    let (top, bottom) = (y < w.y + border, y >= w.bottom() - border);
    Some(match (left, right, top, bottom) {
        (true, _, true, _) => Edge::TopLeft,
        (_, true, true, _) => Edge::TopRight,
        (true, _, _, true) => Edge::BottomLeft,
        (_, true, _, true) => Edge::BottomRight,
        (true, ..) => Edge::Left,
        (_, true, ..) => Edge::Right,
        (_, _, true, _) => Edge::Top,
        (.., true) => Edge::Bottom,
        _ => return None,
    })
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::{frame, Parts};
    use fx_draw::Rect;
    use fx_tokens::Theme;

    const SIZES: [(i32, i32, f32); 4] = [
        (960, 540, 1.0),
        (960, 540, 1.5),
        (2560, 1440, 1.0),
        (2560, 1440, 1.5),
    ];

    fn slots(w: i32, h: i32, scale: f32) -> ShellSlots {
        let parts = Parts {
            header: true,
            ..Parts::default()
        };
        frame(Rect::new(0, 0, w, h), &Theme::dark(scale), parts)
    }

    #[test]
    fn each_part_of_the_window_has_its_zone() {
        for (w, h, scale) in SIZES {
            let s = slots(w, h, scale);
            let zone = |x, y| hit_zone(&s, x, y);
            assert_eq!(zone(w / 2, h / 2), Zone::Content);
            assert_eq!(zone(w / 2, 20), Zone::Caption);
            assert_eq!(zone(0, h / 2), Zone::Resize(Edge::Left));
            assert_eq!(zone(w - 1, h / 2), Zone::Resize(Edge::Right));
            assert_eq!(zone(w / 2, 0), Zone::Resize(Edge::Top));
            assert_eq!(zone(w / 2, h - 1), Zone::Resize(Edge::Bottom));
            assert_eq!(zone(0, 0), Zone::Resize(Edge::TopLeft));
            assert_eq!(zone(w - 1, h - 1), Zone::Resize(Edge::BottomRight));
        }
    }

    #[test]
    fn the_resize_border_does_not_cover_the_buttons() {
        for (w, h, scale) in SIZES {
            let s = slots(w, h, scale);
            // The very corner of the window is the close button.
            assert_eq!(hit_zone(&s, w - 1, 0), Zone::Button(WindowButton::Close));
            for button in s.buttons {
                let zone = hit_zone(&s, button.x, button.y);
                assert!(matches!(zone, Zone::Button(_)), "{zone:?}");
            }
        }
    }
}
