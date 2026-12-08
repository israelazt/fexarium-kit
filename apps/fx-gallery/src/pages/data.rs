//! Status pieces, data pieces and the logo.

use fx_ui::arena::logo::Ink;
use fx_ui::arena::{
    Badge, BadgeKind, Card, FaultBanner, ListRow, Logo, LogoArt, LogoInk, Meter, Progress, Queue,
    SourceState, StatusDot, Toast,
};
use fx_ui::assets::icons;
use fx_ui::draw::Rect;
use fx_ui::tokens::scale;

use super::{id, Canvas};

pub fn status(c: &mut Canvas<'_>) {
    c.heading("FaultBanner");
    for (soft, title) in [
        (false, "Microphone disconnected"),
        (true, "Disk almost full"),
    ] {
        let row = c.row(4.0);
        let banner = FaultBanner {
            title,
            detail: "The camera keeps recording. Plug it back in to continue the audio.",
            soft,
        };
        banner.draw(c.f, c.m, c.t, row);
    }
    c.heading("Badge");
    let row = c.row(2.0);
    badges(c, row);
    c.heading("StatusDot");
    let row = c.row(2.0);
    let columns = c.columns::<4>(row);
    for ((text, state), spot) in [
        ("Console recording", SourceState::Recording),
        ("Camera ready", SourceState::Ready),
        ("Screen off", SourceState::Off),
        ("Mic disconnected", SourceState::Disconnected),
    ]
    .into_iter()
    .zip(columns)
    {
        StatusDot { text, state }.draw(c.f, c.m, c.t, spot);
    }
    c.heading("Toast");
    let row = c.row(10.0);
    let toast = Toast { text: "Take saved" };
    // Its own place is 6rem from the top of the window; here, of this strip.
    let strip = Rect::new(row.x, row.y - c.t.px(scale::SPACE_6), row.w, row.h);
    toast.draw(c.f, c.m, c.t, strip);
}

fn badges(c: &mut Canvas<'_>, row: Rect) {
    let mut x = row.x;
    for (label, icon, kind) in [
        ("Neutral", icons::ARCHIVE, BadgeKind::Neutral),
        ("Stale", icons::HOURGLASS, BadgeKind::Warning),
        ("Decision", icons::CHECK, BadgeKind::Highlight),
        ("Retired", icons::ARCHIVE, BadgeKind::Retired),
    ] {
        let badge = Badge { label, icon, kind };
        let (w, h) = badge.size(c.m, c.t);
        badge.draw(c.f, c.m, c.t, Rect::new(x, row.y, w, h));
        x += w + c.t.px(scale::SPACE_1);
    }
}

pub fn data(c: &mut Canvas<'_>) {
    c.heading("Card");
    cards(c);
    c.heading("Meter");
    for (dbfs, status, too_loud) in [(-20.0, "Level OK", false), (-1.0, "Too loud", true)] {
        let row = c.row(2.0);
        let meter = Meter {
            dbfs,
            status,
            too_loud,
        };
        meter.draw(c.f, c.m, c.t, row);
    }
    c.heading("Progress and queue");
    let row = c.row(5.0);
    let progress = Progress {
        name: "Indexing",
        fraction: 0.62,
        figure: "62 %",
        detail: Some("1,240 of 2,000 files"),
    };
    progress.draw(c.f, c.m, c.t, row);
    let row = c.row(0.5);
    let queue = Queue {
        name: "Review",
        done: 3,
        total: 8,
    };
    queue.draw(c.f, c.m, c.t, row);
    c.heading("ListRow");
    for (i, (name, trailing)) in [("Interview, first part", "12:40"), ("Second part", "08:05")]
        .into_iter()
        .enumerate()
    {
        let row = c.row(4.0);
        let target = id::SPECIMEN + 30 + i as u32;
        let item = ListRow {
            name,
            detail: Some("Recorded today"),
            trailing: Some(trailing),
            icon: None,
            current: i == 0,
            dense: false,
            target,
        };
        item.draw(c.f, c.m, c.t, row, c.ui.state(target));
    }
}

fn cards(c: &mut Canvas<'_>) {
    let height = Card::<u32>::height(c.m, c.t);
    let (row, rest) = c.area.split_top(height);
    c.area = rest.split_top(c.t.px(scale::SPACE_1)).1;
    let columns = c.columns::<3>(row);
    for (i, ((label, value, context, warning), spot)) in [
        ("Notes", "128", "since Monday", false),
        ("To review", "7", "oldest: 12 days", true),
        ("Sources", "4", "all connected", false),
    ]
    .into_iter()
    .zip(columns)
    .enumerate()
    {
        let target = id::SPECIMEN + 40 + i as u32;
        let card = Card {
            label,
            value: Some(value),
            context: Some(context),
            warning,
            target: Some(target),
        };
        card.draw(c.f, c.m, c.t, spot, c.ui.state(target));
    }
}

/// A made-up mark: the kit has no logos of its own.
const SAMPLE_FULL: LogoArt = LogoArt {
    width: 184.0,
    height: 100.0,
    parts: &[
        (
            &[[0.0, 100.0], [40.0, 100.0], [86.0, 0.0], [46.0, 0.0]],
            Ink::Letter,
        ),
        (
            &[[98.0, 100.0], [138.0, 100.0], [184.0, 0.0], [144.0, 0.0]],
            Ink::Letter,
        ),
        (
            &[[54.0, 100.0], [84.0, 100.0], [101.0, 64.0], [71.0, 64.0]],
            Ink::Stripe,
        ),
    ],
};

/// The gallery's mark, for the header.
pub fn sample_logo() -> Logo<'static> {
    Logo {
        full: &SAMPLE_FULL,
        compact: &SAMPLE_FULL,
        ink: LogoInk::Theme,
    }
}

pub fn logo(c: &mut Canvas<'_>) {
    c.heading("Logo: the only piece with diagonals");
    for height in [24.0, 32.0, 96.0, 192.0] {
        let h = c.t.px(height);
        let (row, rest) = c.area.split_top(h);
        c.area = rest.split_top(c.t.px(scale::SPACE_2)).1;
        sample_logo().draw(c.f, c.t, row.x, row.y, h);
        let mono = Logo {
            ink: LogoInk::Mono(c.t.palette.text),
            ..sample_logo()
        };
        mono.draw(c.f, c.t, row.x + c.t.rem(30.0), row.y, h);
    }
}
