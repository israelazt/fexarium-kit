//! A persistent notice of something that keeps failing (`design/system/components/FaultBanner`).

use fx_assets::icons;
use fx_draw::{AccessState, Frame, Measure, Rect, Role, Weight};
use fx_tokens::{scale, Theme, DATA, ROW};

use crate::two_lines::{self, TwoLines};

/// A fault, with its texts already composed.
#[derive(Debug, Clone, Copy)]
pub struct FaultBanner<'a> {
    /// What failed.
    pub title: &'a str,
    /// What still works or what to do.
    pub detail: &'a str,
    /// A soft warning inside a panel instead of the full banner.
    pub soft: bool,
}

impl FaultBanner<'_> {
    /// The height it needs.
    pub fn height(t: &Theme) -> i32 {
        t.px(scale::HEIGHT_MEDIUM)
    }

    /// Draws it in `area`.
    pub fn draw<T>(&self, f: &mut Frame<T>, m: &dyn Measure, t: &Theme, area: Rect) {
        let p = &t.palette;
        let (back, ink, icon) = if self.soft {
            (
                p.band,
                p.text,
                Some((icons::INFO, scale::ICON, p.warning_text)),
            )
        } else {
            (p.fault, p.on_fault, None)
        };
        f.list.fill(area, back);
        let what = TwoLines {
            primary: (self.title, ROW.sized(24, Weight::ExtraBold), ink),
            secondary: Some((self.detail, DATA, ink)),
            secondary_lines: 1,
            icon,
        };
        let inner = area.inset_x(t.px(scale::SPACE_2));
        two_lines::draw(&mut f.list, m, t, inner, &what);
        f.announce(area, Role::Alert, self.title, AccessState::default());
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::testing::*;

    fn banner(title: &str, soft: bool) -> FaultBanner<'_> {
        FaultBanner {
            title,
            detail: "The camera is still recording.",
            soft,
        }
    }

    fn drawn(soft: bool) -> Out {
        let area = Rect::new(0, 0, 480, 64);
        frame(|f| banner("Microphone disconnected", soft).draw(f, &M, &dark(), area))
    }

    #[test]
    fn the_banner_uses_the_fault_colours() {
        let (f, p) = (drawn(false), dark().palette);
        assert!(f.list.uses(p.fault) && f.list.uses(p.on_fault));
    }

    #[test]
    fn the_soft_fault_uses_the_band_colours() {
        let (f, p) = (drawn(true), dark().palette);
        assert!(f.list.uses(p.band) && f.list.uses(p.warning_text));
        assert!(!f.list.uses(p.fault) || p.fault == p.warning_text);
    }

    #[test]
    fn a_long_label_is_shortened_not_overflowed() {
        fits_at_every_scale(18.0, 4.0, |f, t, area| {
            banner(LONG, true).draw(f, &M, t, area)
        });
    }

    #[test]
    fn it_says_its_name_and_state_to_assistive_tech() {
        let f = drawn(false);
        let (name, role, _) = first_node(&f);
        assert_eq!((name, role), ("Microphone disconnected", Role::Alert));
    }
}
