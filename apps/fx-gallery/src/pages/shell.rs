//! A whole app window in small: header, side panel, footer and status bar.

use fx_ui::arena::{
    ActionIcon, ButtonSize, Choice, ListRow, Meter, PrimaryAction, SecondaryButton, State,
};
use fx_ui::assets::icons;
use fx_ui::draw::Rect;
use fx_ui::shell::{
    frame, ActionFooter, Header, Links, Notice, Parts, SidePanel, SideWidth, StatusBar,
    WindowButtons,
};
use fx_ui::tokens::scale;

use super::{data, id, Canvas};

const MODES: [Choice<'static, u32>; 2] = [
    Choice {
        label: "Record",
        target: id::SPECIMEN,
        enabled: true,
    },
    Choice {
        label: "Edit",
        target: id::SPECIMEN + 1,
        enabled: true,
    },
];

const SECONDARY: [SecondaryButton<'static, u32>; 2] = [
    SecondaryButton {
        title: "Export",
        hint: Some("Ctrl+E"),
        icon: Some(icons::DOWNLOAD),
        size: ButtonSize::Large,
        target: id::SPECIMEN + 2,
    },
    SecondaryButton {
        title: "Discard",
        hint: None,
        icon: Some(icons::TRASH_2),
        size: ButtonSize::Large,
        target: id::SPECIMEN + 3,
    },
];

pub fn window(c: &mut Canvas<'_>) {
    let area = c.area;
    let line = c.t.px(scale::STROKE_SEPARATOR);
    c.f.list.outline(area, line, c.t.palette.line);
    let inner = area.inset(line);
    let side = c.ui.panel_open.then_some(SideWidth::List);
    let parts = Parts {
        header: true,
        status_bar: true,
        footer: 1,
        side_panel: side,
    };
    let slots = frame(inner, c.t, parts);
    header(c, slots.header);
    body(c, slots.body);
    panel(c, slots.side);
    footer(c, slots.footer);
    let bar = StatusBar {
        left: "3 takes, 21 min",
        right: "Connected",
        notice: Some(Notice {
            text: "1 file could not be read",
            icon: icons::INFO,
            target: id::SPECIMEN + 4,
        }),
    };
    bar.draw(c.f, c.m, c.t, slots.status, State::IDLE);
}

fn header(c: &mut Canvas<'_>, area: Rect) {
    let toggle = [fx_ui::arena::IconButton {
        kind: fx_ui::arena::IconKind::App(icons::PANEL_RIGHT),
        name: "Show or hide takes",
        target: id::PANEL,
    }];
    let header = Header {
        logo: Some(data::sample_logo()),
        brand: "Example",
        links: Links::Modes(&MODES),
        active: 0,
        status: "48 kHz, 24-bit, mono",
        actions: &toggle,
        window: Some(WindowButtons {
            names: ["Minimise", "Maximise", "Close"],
            targets: [id::SPECIMEN + 5, id::SPECIMEN + 6, id::SPECIMEN + 7],
            maximized: false,
        }),
        hover: None,
        focus: None,
    };
    header.draw(c.f, c.m, c.t, area);
}

fn body(c: &mut Canvas<'_>, area: Rect) {
    c.f.list.fill(area, c.t.palette.panel);
    let inner = area.inset_x(c.t.px(scale::SPACE_2));
    let middle = Rect::new(inner.x, inner.y + inner.h / 2, inner.w, c.t.rem(2.0));
    let meter = Meter {
        dbfs: -14.0,
        status: "Level OK",
        too_loud: false,
    };
    meter.draw(c.f, c.m, c.t, middle);
}

fn panel(c: &mut Canvas<'_>, slot: Rect) {
    let panel = SidePanel {
        title: "Takes",
        hide_name: "Hide takes",
        width: SideWidth::List,
        target: id::PANEL,
    };
    let content = panel.draw(c.f, c.m, c.t, slot, State::IDLE);
    if content.is_empty() {
        return;
    }
    let height = ListRow::<u32>::height(c.t, false);
    for (i, name) in ["Take 3", "Take 2", "Take 1"].into_iter().enumerate() {
        let row = ListRow {
            name,
            detail: Some("Ready"),
            trailing: Some("07:00"),
            icon: None,
            current: i == 0,
            dense: false,
            target: id::SPECIMEN + 50 + i as u32,
        };
        let spot = Rect::new(content.x, content.y + height * i as i32, content.w, height);
        row.draw(c.f, c.m, c.t, spot, State::IDLE);
    }
}

fn footer(c: &mut Canvas<'_>, area: Rect) {
    let footer = ActionFooter {
        primary: PrimaryAction {
            title: "Record",
            hint: Some("Space"),
            icon: ActionIcon::Record,
            recording: false,
            target: id::SPECIMEN + 8,
        },
        secondary: &SECONDARY,
        hover: None,
        hover_ms: 0,
        focus: None,
    };
    footer.draw(c.f, c.m, c.t, area);
}
