//! What the component tests share.

use fx_draw::testing::FakeMeasure;
use fx_draw::{Frame, Rect};
use fx_tokens::Theme;

pub const M: FakeMeasure = FakeMeasure;

pub fn dark() -> Theme {
    Theme::dark(1.0)
}

pub type Out = Frame<u32>;

/// A frame with one component drawn by `draw`.
pub fn frame(draw: impl FnOnce(&mut Out)) -> Out {
    let mut f = Out::default();
    draw(&mut f);
    f
}

/// Draws at 100, 125 and 150 % in an area of `w` × `h` rem and checks nothing leaves it.
pub fn fits_at_every_scale(w: f32, h: f32, draw: impl Fn(&mut Out, &Theme, Rect)) {
    for scale in [1.0, 1.25, 1.5] {
        let t = Theme::dark(scale);
        let area = Rect::new(t.rem(1.0), t.rem(1.0), t.rem(w), t.rem(h));
        let mut f = Out::default();
        draw(&mut f, &t, area);
        assert!(f.list.items().count() > 0, "nothing drawn at {scale}");
        assert!(!f.list.leaves(area), "leaves its area at {scale}");
    }
}

/// The accessible name and state of the first node.
pub fn first_node(f: &Out) -> (&str, fx_draw::Role, fx_draw::AccessState) {
    let node = &f.access[0];
    (f.name_of(node), node.role, node.state)
}

pub const LONG: &str = "A label so long that it could never fit inside this control at all";
