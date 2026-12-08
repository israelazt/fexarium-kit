//! A one-figure summary (`design/system/components/Card`). No data, no card.

use fx_draw::text::stack;
use fx_draw::{AccessState, Frame, Measure, Rect, Role};
use fx_tokens::{scale, Theme, ACTION, BODY, DATA};

use crate::common::{label, run};
use crate::{focus_outline, State};

/// Label, large number and a line of context.
#[derive(Debug, Clone, Copy)]
pub struct Card<'a, T> {
    /// What the number is.
    pub label: &'a str,
    /// The number; `None` when there is no real data, and then nothing is drawn.
    pub value: Option<&'a str>,
    /// A line under it.
    pub context: Option<&'a str>,
    /// Something to solve: on the warning band.
    pub warning: bool,
    /// Where a press leads, if anywhere.
    pub target: Option<T>,
}

impl<T: Clone> Card<'_, T> {
    /// The height it needs.
    pub fn height(m: &dyn Measure, t: &Theme) -> i32 {
        let gap = t.px(scale::SPACE_0_35);
        let caps: i32 = [BODY, ACTION, DATA]
            .iter()
            .map(|style| m.metrics(t.font(*style)).cap_height)
            .sum();
        // The room a descender needs under the last line is part of the padding.
        caps + 2 * gap + 2 * t.px(scale::SPACE_1) + t.px(scale::SPACE_0_5)
    }

    /// Draws it in `area`.
    pub fn draw(&self, f: &mut Frame<T>, m: &dyn Measure, t: &Theme, area: Rect, state: State) {
        let Some(value) = self.value else {
            return;
        };
        let state = state.effective();
        let p = &t.palette;
        let (back, ink, dim) = if self.warning {
            (p.band, p.warning_text, p.warning_text)
        } else {
            (p.panel, p.text, p.text_secondary)
        };
        f.list.fill(area, back);
        let inner = area.inset_x(t.px(scale::SPACE_2));
        let gap = t.px(scale::SPACE_0_35);
        let figure = ACTION.tabular();
        let top = area.y + t.px(scale::SPACE_1);
        let (title, number) = stack(top, t.font(BODY), t.font(figure), gap, m);
        let across = |r: Rect| Rect::new(inner.x, r.y, inner.w, r.h);
        let title = across(title);
        f.list.text(title, self.label, run(t, BODY, dim).top());
        let number = across(number);
        label(
            &mut f.list,
            number,
            value,
            figure,
            run(t, figure, ink).top(),
        );
        if let Some(context) = self.context {
            let baseline = number.y + m.metrics(t.font(figure)).ascent;
            let top = baseline - m.metrics(t.font(figure)).cap_height;
            let (_, below) = stack(top, t.font(figure), t.font(DATA), gap, m);
            f.list.text(across(below), context, run(t, DATA, ink).top());
        }
        if state.focused {
            focus_outline(&mut f.list, area, ink, t);
        }
        let role = match &self.target {
            Some(target) if state.enabled => {
                f.hit(area, target.clone());
                Role::Button
            }
            _ => Role::Status,
        };
        f.announce(area, role, self.label, AccessState::default());
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::testing::*;

    fn card<'a>(label: &'a str, value: Option<&'a str>) -> Card<'a, u32> {
        Card {
            label,
            value,
            context: Some("since Monday"),
            warning: false,
            target: Some(1),
        }
    }

    #[test]
    fn a_card_without_data_draws_nothing() {
        let area = Rect::new(0, 0, 240, 140);
        let f = frame(|f| card("Notes", None).draw(f, &M, &dark(), area, State::IDLE));
        assert_eq!(f.list.items().count(), 0);
        assert!(f.hits.is_empty() && f.access.is_empty());
    }

    #[test]
    fn it_fits_at_125_and_150_percent_without_cutting_text() {
        fits_at_every_scale(15.0, 9.0, |f, t, area| {
            let area = Rect::new(area.x, area.y, area.w, Card::<u32>::height(&M, t));
            card("Notes", Some("128")).draw(f, &M, t, area, State::FOCUSED);
        });
    }

    #[test]
    fn a_long_label_is_shortened_not_overflowed() {
        fits_at_every_scale(10.0, 9.0, |f, t, area| {
            card(LONG, Some(LONG)).draw(f, &M, t, area, State::IDLE);
        });
    }

    #[test]
    fn it_says_its_name_and_state_to_assistive_tech() {
        let area = Rect::new(0, 0, 240, 140);
        let f = frame(|f| card("Notes", Some("128")).draw(f, &M, &dark(), area, State::IDLE));
        let (name, role, _) = first_node(&f);
        assert_eq!((name, role), ("Notes", Role::Button));
    }
}
