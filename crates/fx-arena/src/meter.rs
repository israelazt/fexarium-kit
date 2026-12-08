//! A real-time level in rectangular segments (`design/system/components/Meter`). The app computes
//! the level off the interface thread.

use fx_draw::{AccessState, Frame, Measure, Rect, Role};
use fx_tokens::{scale, Theme, BODY};

use crate::common::run;

/// The level above which each segment is lit, in dBFS.
const SEGMENT_DB: [f32; 24] = [
    -48.0, -46.0, -44.0, -42.0, -40.0, -38.0, -36.0, -34.0, -32.0, -30.0, -28.0, -26.0, -24.0,
    -22.0, -20.0, -18.0, -16.0, -14.0, -12.0, -9.75, -7.5, -5.25, -3.0, -1.5,
];
/// From here a segment is in the orange zone.
const NEAR_DB: f32 = -12.0;
/// From here a segment is in the red zone.
const LOUD_DB: f32 = -3.0;
const STATUS_REM: f32 = 12.0;

/// A level and what it means.
#[derive(Debug, Clone, Copy)]
pub struct Meter<'a> {
    /// The level now.
    pub dbfs: f32,
    /// What the text next to it says.
    pub status: &'a str,
    /// The status is a warning.
    pub too_loud: bool,
}

/// How many segments are lit at a level.
pub fn lit(dbfs: f32) -> usize {
    SEGMENT_DB.iter().filter(|&&floor| dbfs > floor).count()
}

impl Meter<'_> {
    /// Draws it in `area`: the segments, and the status in a fixed width at the right.
    pub fn draw<T>(&self, f: &mut Frame<T>, _m: &dyn Measure, t: &Theme, area: Rect) {
        let p = &t.palette;
        let status_w = t.rem(STATUS_REM).min(area.w / 2);
        let (status, rest) = area.split_right(status_w);
        let (_, segments) = rest.split_right(rest.w);
        let segments = Rect::new(
            segments.x,
            segments.y,
            rest.w - t.px(scale::SPACE_1),
            segments.h,
        );
        let gap = t.px(scale::SPACE_0_5);
        let height = t.rem(2.0).min(area.h);
        let y = area.y + (area.h - height) / 2;
        let count = SEGMENT_DB.len() as i32;
        // Narrow meters lose the gap before they lose segments.
        let gap = gap.min(segments.w / (3 * count));
        let pitch = segments.w + gap;
        let on = lit(self.dbfs);
        for (i, &floor) in SEGMENT_DB.iter().enumerate() {
            let x = segments.x + pitch * i as i32 / count;
            let next = segments.x + pitch * (i as i32 + 1) / count;
            let color = if i >= on {
                p.panel2
            } else if floor >= LOUD_DB {
                p.rec_dot
            } else if floor >= NEAR_DB {
                p.fault
            } else {
                p.accent
            };
            f.list.fill(Rect::new(x, y, next - x - gap, height), color);
        }
        let ink = if self.too_loud {
            p.warning_text
        } else {
            p.text_secondary
        };
        f.list.text(status, self.status, run(t, BODY, ink));
        let node = AccessState {
            value: Some((on * 100 / SEGMENT_DB.len()) as i32),
            ..AccessState::default()
        };
        f.announce(area, Role::Status, self.status, node);
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::testing::*;

    const AREA: Rect = Rect::new(0, 0, 640, 48);

    fn drawn(dbfs: f32) -> Out {
        let meter = Meter {
            dbfs,
            status: "Level OK",
            too_loud: false,
        };
        frame(|f| meter.draw(f, &M, &dark(), AREA))
    }

    fn count(f: &Out, color: fx_draw::Rgba) -> usize {
        f.list.fills().filter(|f| f.1 == color).count()
    }

    #[test]
    fn the_meter_lights_the_right_zone_for_each_level() {
        let p = dark().palette;
        for (db, mint, orange, red) in [
            (-100.0, 0, 0, 0),
            (-20.0, 14, 0, 0),
            (-6.0, 18, 3, 0),
            (0.0, 18, 4, 2),
        ] {
            let f = drawn(db);
            assert_eq!(count(&f, p.accent), mint, "{db}");
            assert_eq!(count(&f, p.fault), orange, "{db}");
            assert_eq!(count(&f, p.rec_dot), red, "{db}");
            assert_eq!(f.list.fills().count(), 24);
        }
    }

    #[test]
    fn it_fits_at_125_and_150_percent_without_cutting_text() {
        fits_at_every_scale(40.0, 3.0, |f, t, area| {
            let meter = Meter {
                dbfs: -3.0,
                status: "Too loud: move back a little",
                too_loud: true,
            };
            meter.draw(f, &M, t, area);
        });
    }

    #[test]
    fn it_says_its_name_and_state_to_assistive_tech() {
        let f = drawn(0.0);
        let (name, _, state) = first_node(&f);
        assert_eq!((name, state.value), ("Level OK", Some(100)));
    }
}
