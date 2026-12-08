//! The header (`design/system/components/Header`): brand and modes at the left, status, actions
//! and window buttons at the right. The status shortens and then goes; the modes never do.

use fx_arena::{
    active_bar, focus_outline, label, motion, text_width, Choice, IconButton, IconKind, Logo,
    State, WindowButton,
};
use fx_draw::{AccessState, Frame, Measure, Rect, Role, TextRun, Weight};
use fx_tokens::{scale, Theme, BODY, BRAND, DATA};

use crate::frame::window_button_rects;

/// The links next to the brand.
#[derive(Debug, Clone, Copy)]
pub enum Links<'a, T> {
    /// The modes of the app: each keeps its own width.
    Modes(&'a [Choice<'a, T>]),
    /// Open documents or sessions: they shrink when there is no room.
    Tabs(&'a [Choice<'a, T>]),
}

impl<'a, T> Links<'a, T> {
    fn items(&self) -> &'a [Choice<'a, T>] {
        match *self {
            Self::Modes(items) | Self::Tabs(items) => items,
        }
    }
}

/// The three window buttons: minimise, maximise or restore, close.
#[derive(Debug, Clone, Copy)]
pub struct WindowButtons<'a, T> {
    /// Their accessible names.
    pub names: [&'a str; 3],
    /// What each one asks for.
    pub targets: [T; 3],
    /// The window is maximised.
    pub maximized: bool,
}

/// A control of the header, to say which has the pointer or the focus.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum HeaderPart {
    /// A mode or tab.
    Link(usize),
    /// An action of the app.
    Action(usize),
    /// A window button, 0 to 2.
    Window(usize),
}

/// What the header shows. Texts come already translated.
#[derive(Debug, Clone, Copy)]
pub struct Header<'a, T> {
    /// The app's mark.
    pub logo: Option<Logo<'a>>,
    /// The app's name.
    pub brand: &'a str,
    /// Modes or tabs.
    pub links: Links<'a, T>,
    /// The link that is on.
    pub active: usize,
    /// A technical status ("48 kHz, 24-bit").
    pub status: &'a str,
    /// Buttons of the app, before the window buttons.
    pub actions: &'a [IconButton<'a, T>],
    /// The window buttons; `None` if the system draws them.
    pub window: Option<WindowButtons<'a, T>>,
    /// The control under the pointer.
    pub hover: Option<HeaderPart>,
    /// The control with the keyboard focus.
    pub focus: Option<HeaderPart>,
}

const LOGO_PX: f32 = 32.0;
/// The lean of the name, in degrees: it follows the slanted logo beside it, with less of an
/// angle so that it still reads well. Only the name leans.
const BRAND_SLANT_DEG: u8 = 20;
/// Narrower than this the status says nothing useful.
const STATUS_MIN_REM: f32 = 4.0;

/// Where the two pieces and the status are.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
struct Pieces {
    left: Rect,
    right: Rect,
    status: Rect,
}

impl<T: Clone> Header<'_, T> {
    fn state(&self, part: HeaderPart) -> State {
        let mut state = if self.hover == Some(part) {
            State::HOVER
        } else {
            State::IDLE
        };
        state.focused = self.focus == Some(part);
        state
    }

    fn link_width(&self, m: &dyn Measure, t: &Theme, text: &str) -> i32 {
        // Measured in the active weight, so choosing does not move anything.
        let heavy = t.font(BODY.sized(BODY.size_px, Weight::ExtraBold));
        m.width(text, heavy) + 2 * t.px(scale::SPACE_2)
    }

    fn brand_width(&self, f: &mut Frame<T>, m: &dyn Measure, t: &Theme) -> i32 {
        let logo = self.logo.map_or(0, |logo| {
            logo.width(t, t.px(LOGO_PX)) + t.px(scale::SPACE_1)
        });
        logo + text_width(&mut f.list, m, t, self.brand, BRAND)
    }

    /// Splits the header into its two pieces, with the background between them.
    fn pieces(&self, f: &mut Frame<T>, m: &dyn Measure, t: &Theme, area: Rect) -> Pieces {
        let pad = t.px(scale::SPACE_2);
        let gap = t.px(scale::SPACE_0_5);
        let height = t.px(scale::HEIGHT_STATUS);
        let links: i32 = self
            .links
            .items()
            .iter()
            .map(|link| self.link_width(m, t, link.label))
            .sum();
        let trailing = if links == 0 { pad } else { 0 };
        let wanted = pad + self.brand_width(f, m, t) + pad + links + trailing;
        let buttons = if self.window.is_some() {
            3 * t.px(scale::WINDOW_BUTTON_WIDTH)
        } else {
            0
        };
        let fixed = pad + buttons + height * self.actions.len() as i32;
        let left_w = wanted.min((area.w - gap - fixed).max(0));
        let room = area.w - left_w - gap - fixed - t.px(scale::SPACE_1);
        let status_w = m.width(self.status, t.font(DATA));
        let shown = if status_w <= room {
            status_w
        } else if room >= t.rem(STATUS_MIN_REM) {
            room
        } else {
            0
        };
        let right_w = fixed
            + if shown > 0 {
                shown + t.px(scale::SPACE_1)
            } else {
                0
            };
        let right = Rect::new(area.right() - right_w, area.y, right_w, height);
        Pieces {
            left: Rect::new(area.x, area.y, left_w, area.h),
            right,
            status: Rect::new(right.x + pad, area.y, shown, height),
        }
    }

    /// Draws it in the header slot.
    pub fn draw(&self, f: &mut Frame<T>, m: &dyn Measure, t: &Theme, area: Rect) {
        let pieces = self.pieces(f, m, t, area);
        let p = &t.palette;
        f.list.fill(pieces.left, p.panel);
        f.list.fill(pieces.right, p.panel);
        self.brand(f, m, t, pieces.left);
        if !pieces.status.is_empty() {
            let run = TextRun::new(t.font(DATA), p.text_secondary);
            f.list.text(pieces.status, self.status, run);
        }
        self.right_buttons(f, m, t, area);
    }

    fn brand(&self, f: &mut Frame<T>, m: &dyn Measure, t: &Theme, left: Rect) {
        let pad = t.px(scale::SPACE_2);
        let mut x = left.x + pad;
        if let Some(logo) = self.logo {
            let h = t.px(LOGO_PX);
            let used = logo.draw(f, t, x, left.y + (left.h - h) / 2, h);
            x += used.w + t.px(scale::SPACE_1);
        }
        let width = text_width(&mut f.list, m, t, self.brand, BRAND).min(left.right() - x);
        let name = Rect::new(x, left.y, width, left.h);
        let run = TextRun::new(t.font(BRAND), t.palette.text).slanted(BRAND_SLANT_DEG);
        label(&mut f.list, name, self.brand, BRAND, run);
        x += width + pad;
        self.draw_links(f, m, t, Rect::new(x, left.y, left.right() - x, left.h));
    }

    fn draw_links(&self, f: &mut Frame<T>, m: &dyn Measure, t: &Theme, area: Rect) {
        let items = self.links.items();
        let wanted: i32 = items.iter().map(|l| self.link_width(m, t, l.label)).sum();
        let shrink = wanted > area.w;
        let mut x = area.x;
        for (i, link) in items.iter().enumerate() {
            let mut w = self.link_width(m, t, link.label);
            if shrink {
                // Tabs share the room evenly; modes keep their proportion.
                w = match self.links {
                    Links::Tabs(_) => area.w / items.len() as i32,
                    Links::Modes(_) => w * area.w / wanted.max(1),
                };
            }
            self.link(f, t, Rect::new(x, area.y, w.max(0), area.h), i);
            x += w;
        }
    }

    fn link(&self, f: &mut Frame<T>, t: &Theme, spot: Rect, i: usize) {
        let link = &self.links.items()[i];
        let active = i == self.active;
        let state = self.state(HeaderPart::Link(i));
        let p = &t.palette;
        let (ink, weight) = if active {
            (p.text, Weight::ExtraBold)
        } else {
            let hover = state.hover && link.enabled;
            (
                motion::small_hover(p.text_secondary, p.panel, hover),
                BODY.weight,
            )
        };
        let style = BODY.sized(BODY.size_px, weight);
        let run = TextRun::new(t.font(style), ink).center();
        f.list
            .text(spot.inset_x(t.px(scale::SPACE_0_5)), link.label, run);
        if active {
            active_bar(&mut f.list, spot, t);
        }
        if state.focused {
            focus_outline(&mut f.list, spot, ink, t);
        }
        if link.enabled {
            f.hit(spot, link.target.clone());
        }
        let node = AccessState {
            current: active,
            disabled: !link.enabled,
            ..AccessState::default()
        };
        f.announce(spot, Role::Button, link.label, node);
    }

    fn right_buttons(&self, f: &mut Frame<T>, m: &dyn Measure, t: &Theme, area: Rect) {
        let spots = window_button_rects(area, t);
        let mut right = if self.window.is_some() {
            spots[0].x
        } else {
            area.right()
        };
        let side = t.px(scale::HEIGHT_STATUS);
        for (i, action) in self.actions.iter().enumerate().rev() {
            right -= side;
            let spot = Rect::new(right, area.y, side, side);
            action.draw(f, m, t, spot, self.state(HeaderPart::Action(i)));
        }
        let Some(window) = &self.window else {
            return;
        };
        let middle = if window.maximized {
            WindowButton::Restore
        } else {
            WindowButton::Maximize
        };
        let kinds = [WindowButton::Minimize, middle, WindowButton::Close];
        for (i, spot) in spots.into_iter().enumerate() {
            let button = IconButton {
                kind: IconKind::Window(kinds[i]),
                name: window.names[i],
                target: window.targets[i].clone(),
            };
            button.draw(f, m, t, spot, self.state(HeaderPart::Window(i)));
        }
    }
}

#[cfg(test)]
mod tests;
