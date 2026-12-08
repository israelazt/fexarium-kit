//! The gallery's window: a header, the list of pages, one page and a status bar.
//!
//! Nothing here allocates once the frame has its capacity (the zero-allocation test depends
//! on it): texts are constants or already formatted in [`Ui`].

mod brand;
mod controls;
mod data;
mod foundations;
mod shell;

use fx_ui::arena::{IconButton, IconKind, ListRow, SectionTitle, State, Toast};
use fx_ui::assets::icons;
use fx_ui::draw::{Frame, Measure, Rect};
use fx_ui::shell::{frame, Header, HeaderPart, Links, Parts, StatusBar, WindowButtons};
use fx_ui::tokens::{scale, Theme};

/// What a press on something of the gallery means.
pub mod id {
    /// Changes between dark and light.
    pub const THEME: u32 = 1;
    /// Window buttons.
    pub const MINIMIZE: u32 = 2;
    /// Maximise or restore.
    pub const MAXIMIZE: u32 = 3;
    /// Close.
    pub const CLOSE: u32 = 4;
    /// The primary action: shows a toast and records.
    pub const RECORD: u32 = 5;
    /// The switch of the choosing page.
    pub const SWITCH: u32 = 6;
    /// The select box.
    pub const SELECT: u32 = 7;
    /// The slider.
    pub const SLIDER: u32 = 8;
    /// The side panel button of the shell page.
    pub const PANEL: u32 = 9;
    /// The first page; the others follow.
    pub const PAGE: u32 = 100;
    /// The first segment.
    pub const SEGMENT: u32 = 200;
    /// The first option of the select.
    pub const OPTION: u32 = 300;
    /// Anything that only shows its states.
    pub const SPECIMEN: u32 = 1000;
}

/// What the gallery remembers.
#[derive(Debug, Clone)]
pub struct Ui {
    /// The page on screen.
    pub page: usize,
    /// The light theme is on.
    pub light: bool,
    /// What is under the pointer.
    pub hover: Option<u32>,
    /// How long the pointer has been there.
    pub hover_ms: u32,
    /// What has the keyboard focus.
    pub focus: Option<u32>,
    /// The window is maximised.
    pub maximized: bool,
    /// The record action is on.
    pub recording: bool,
    /// A toast is showing.
    pub toast: bool,
    /// The switch.
    pub switch_on: bool,
    /// The chosen segment.
    pub segment: usize,
    /// The select is open.
    pub select_open: bool,
    /// The chosen option.
    pub option: usize,
    /// The slider, from 0 to 100.
    pub volume: u8,
    /// The slider's value as text.
    pub volume_text: String,
    /// The side panel of the shell page shows.
    pub panel_open: bool,
}

impl Ui {
    /// A page with nothing under the pointer.
    pub fn still(page: usize) -> Self {
        Self {
            page,
            light: false,
            hover: None,
            hover_ms: 0,
            focus: None,
            maximized: false,
            recording: false,
            toast: false,
            switch_on: true,
            segment: 1,
            select_open: false,
            option: 0,
            volume: 80,
            volume_text: "80 %".to_string(),
            panel_open: true,
        }
    }

    /// Moves the slider.
    pub fn set_volume(&mut self, volume: u8) {
        self.volume = volume.min(100);
        self.volume_text = format!("{} %", self.volume);
    }

    /// How the control with `id` looks now.
    pub fn state(&self, id: u32) -> State {
        State {
            hover: self.hover == Some(id),
            hover_ms: self.hover_ms,
            focused: self.focus == Some(id),
            ..State::IDLE
        }
    }

    /// Changes what a press on `target` changes.
    pub fn press(&mut self, target: u32) {
        match target {
            id::THEME => self.light = !self.light,
            id::RECORD => {
                self.recording = !self.recording;
                self.toast = !self.recording;
            }
            id::SWITCH => self.switch_on = !self.switch_on,
            id::SELECT => self.select_open = !self.select_open,
            id::PANEL => self.panel_open = !self.panel_open,
            id::SEGMENT..id::OPTION => self.segment = (target - id::SEGMENT) as usize,
            id::OPTION..id::SPECIMEN => {
                self.option = (target - id::OPTION) as usize;
                self.select_open = false;
            }
            id::PAGE..id::SEGMENT => {
                self.page = (target - id::PAGE) as usize;
                self.select_open = false;
                self.toast = false;
            }
            _ => {}
        }
    }
}

/// Where a page draws, from top to bottom.
pub struct Canvas<'a> {
    /// The frame.
    pub f: &'a mut Frame<u32>,
    /// Text measures.
    pub m: &'a dyn Measure,
    /// The theme.
    pub t: &'a Theme,
    /// The gallery's state.
    pub ui: &'a Ui,
    /// What is left of the page.
    pub area: Rect,
}

impl Canvas<'_> {
    /// Takes a strip of `rem` from the top, and a gap after it.
    pub fn row(&mut self, rem: f32) -> Rect {
        let (row, rest) = self.area.split_top(self.t.rem(rem));
        self.area = rest.split_top(self.t.px(scale::SPACE_1)).1;
        row
    }

    /// A section title.
    pub fn heading(&mut self, title: &str) {
        let row = self.row(2.0);
        let heading = SectionTitle { title, value: None };
        heading.draw(self.f, self.m, self.t, row);
    }

    /// `row` cut into `N` equal columns with a gap between them.
    pub fn columns<const N: usize>(&self, row: Rect) -> [Rect; N] {
        let gap = self.t.px(scale::SPACE_1);
        let count = N as i32;
        std::array::from_fn(|i| {
            let at = |n: i32| (row.w + gap) * n / count;
            let i = i as i32;
            Rect::new(row.x + at(i), row.y, at(i + 1) - at(i) - gap, row.h)
        })
    }
}

/// A page of the gallery.
pub struct Page {
    /// Its name in the list.
    pub name: &'static str,
    /// Its name in files.
    pub slug: &'static str,
    draw: fn(&mut Canvas<'_>),
}

macro_rules! page {
    ($name:literal, $slug:literal, $draw:path) => {
        Page {
            name: $name,
            slug: $slug,
            draw: $draw,
        }
    };
}

/// Every page, in order.
pub const PAGES: &[Page] = &[
    page!("Palette", "palette", foundations::palette),
    page!("Scale", "scale", foundations::sizes),
    page!("Type", "type", foundations::typography),
    page!("Text", "text", foundations::text),
    page!("Actions", "actions", controls::actions),
    page!("Choosing", "choosing", controls::choosing),
    page!("Inputs", "inputs", controls::inputs),
    page!("Status", "status", data::status),
    page!("Data", "data", data::data),
    page!("Logo", "logo", data::logo),
    page!("Window", "window", shell::window),
];

const NAV_REM: f32 = 12.0;

/// Builds the whole window.
pub fn build(f: &mut Frame<u32>, m: &dyn Measure, t: &Theme, ui: &Ui, window: Rect) {
    let parts = Parts {
        header: true,
        status_bar: true,
        ..Parts::default()
    };
    let slots = frame(window, t, parts);
    header(f, m, t, ui, slots.header);
    let (nav, rest) = slots.body.split_left(t.rem(NAV_REM));
    navigation(f, m, t, ui, nav);
    let page = &PAGES[ui.page.min(PAGES.len() - 1)];
    let mut canvas = Canvas {
        f,
        m,
        t,
        ui,
        area: rest.inset_x(t.px(scale::SPACE_2)),
    };
    (page.draw)(&mut canvas);
    let bar: StatusBar<'_, u32> = StatusBar {
        left: "F6: keyboard focus",
        right: if ui.light {
            "Light theme"
        } else {
            "Dark theme"
        },
        notice: None,
    };
    bar.draw(f, m, t, slots.status, State::IDLE);
    if ui.toast {
        let toast = Toast { text: "Take saved" };
        toast.draw(f, m, t, window);
    }
}

fn header(f: &mut Frame<u32>, m: &dyn Measure, t: &Theme, ui: &Ui, area: Rect) {
    let theme = [IconButton {
        kind: IconKind::App(icons::EYE),
        name: "Change theme",
        target: id::THEME,
    }];
    let hover = ui.hover.and_then(|target| match target {
        id::THEME => Some(HeaderPart::Action(0)),
        id::MINIMIZE..=id::CLOSE => Some(HeaderPart::Window((target - id::MINIMIZE) as usize)),
        _ => None,
    });
    let header = Header {
        logo: Some(brand::logo()),
        brand: "Fexarium Kit",
        links: Links::Modes(&[]),
        active: 0,
        status: "Gallery",
        actions: &theme,
        window: Some(WindowButtons {
            names: ["Minimise", "Maximise", "Close"],
            targets: [id::MINIMIZE, id::MAXIMIZE, id::CLOSE],
            maximized: ui.maximized,
        }),
        hover,
        focus: (ui.focus == Some(id::THEME)).then_some(HeaderPart::Action(0)),
    };
    header.draw(f, m, t, area);
}

fn navigation(f: &mut Frame<u32>, m: &dyn Measure, t: &Theme, ui: &Ui, area: Rect) {
    f.list.fill(area, t.palette.panel);
    let height = ListRow::<u32>::height(t, true);
    for (i, page) in PAGES.iter().enumerate() {
        let target = id::PAGE + i as u32;
        let row = ListRow {
            name: page.name,
            detail: None,
            trailing: None,
            icon: None,
            current: i == ui.page,
            dense: true,
            target,
        };
        let spot = Rect::new(area.x, area.y + height * i as i32, area.w, height);
        row.draw(f, m, t, spot, ui.state(target));
    }
}
