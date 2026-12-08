//! Actions, choosing and inputs, each with its states.

use fx_ui::arena::{
    ActionIcon, ButtonSize, Choice, Field, IconButton, IconKind, Pointed, PrimaryAction,
    SecondaryButton, SegmentedControl, Select, Slider, State, Switch, WindowButton,
};
use fx_ui::assets::icons;
use fx_ui::draw::Rect;
use fx_ui::tokens::scale;

use super::{id, Canvas};

pub fn actions(c: &mut Canvas<'_>) {
    c.heading("PrimaryAction: press the first one");
    primary(c);
    c.heading("SecondaryButton");
    secondary(c);
    c.heading("IconButton");
    let row = c.row(2.0);
    icon_buttons(c, row);
}

fn action(title: &'static str, recording: bool, target: u32) -> PrimaryAction<'static, u32> {
    PrimaryAction {
        title,
        hint: Some("Space"),
        icon: ActionIcon::Record,
        recording,
        target,
    }
}

fn primary(c: &mut Canvas<'_>) {
    let live = c.ui.state(id::RECORD);
    let title = if c.ui.recording { "Stop" } else { "Record" };
    let specimens = [
        (action(title, c.ui.recording, id::RECORD), live),
        (action("Hover", false, id::SPECIMEN), State::HOVER),
        (action("Recording", true, id::SPECIMEN + 1), State::IDLE),
        (action("Focus", false, id::SPECIMEN + 2), State::FOCUSED),
        (action("Disabled", false, id::SPECIMEN + 3), State::DISABLED),
    ];
    let row = c.row(6.0);
    let first = c.columns::<3>(row);
    let row = c.row(6.0);
    let second = c.columns::<3>(row);
    for ((what, state), spot) in specimens.into_iter().zip(first.into_iter().chain(second)) {
        what.draw(c.f, c.m, c.t, spot, state);
    }
}

fn secondary(c: &mut Canvas<'_>) {
    for (size, height) in [(ButtonSize::Large, 6.0), (ButtonSize::Medium, 4.0)] {
        let row = c.row(height);
        let spots = c.columns::<3>(row);
        let states = [State::IDLE, State::FOCUSED, State::DISABLED];
        for (i, (state, spot)) in states.into_iter().zip(spots).enumerate() {
            let target = id::SPECIMEN + 10 + i as u32 + 3 * size as u32;
            let button = SecondaryButton {
                title: "Export",
                hint: Some("Ctrl+E"),
                icon: Some(icons::DOWNLOAD),
                size,
                target,
            };
            let state = if i == 0 { c.ui.state(target) } else { state };
            button.draw(c.f, c.m, c.t, spot, state);
        }
    }
}

fn icon_buttons(c: &mut Canvas<'_>, row: Rect) {
    let kinds = [
        IconKind::App(icons::PLUS),
        IconKind::App(icons::TRASH_2),
        IconKind::App(icons::PANEL_RIGHT),
        IconKind::Window(WindowButton::Minimize),
        IconKind::Window(WindowButton::Maximize),
        IconKind::Window(WindowButton::Close),
    ];
    let mut x = row.x;
    for (i, kind) in kinds.into_iter().enumerate() {
        let target = id::SPECIMEN + 20 + i as u32;
        let button = IconButton {
            kind,
            name: "Sample",
            target,
        };
        let (w, h) = button.size(c.t);
        button.draw(c.f, c.m, c.t, Rect::new(x, row.y, w, h), c.ui.state(target));
        x += w + c.t.px(scale::SPACE_0_5);
    }
}

const fn choice(label: &'static str, target: u32) -> Choice<'static, u32> {
    Choice {
        label,
        target,
        enabled: true,
    }
}

const SEGMENTS: [Choice<'static, u32>; 3] = [
    choice("Soft", id::SEGMENT),
    choice("Medium", id::SEGMENT + 1),
    choice("Strong", id::SEGMENT + 2),
];

pub fn choosing(c: &mut Canvas<'_>) {
    c.heading("SegmentedControl");
    for dense in [false, true] {
        let row = c.row(3.0);
        let control = SegmentedControl {
            name: "Noise removal",
            options: &SEGMENTS,
            selected: c.ui.segment,
            dense,
        };
        let on = Pointed {
            hover: c.ui.hover.and_then(segment_index),
            focus: c.ui.focus.and_then(segment_index),
        };
        control.draw(c.f, c.m, c.t, row, on);
    }
    c.heading("Switch: on, off, recording, disabled");
    let row = c.row(3.0);
    let (w, h) = Switch::<u32>::size(c.t);
    let live = if c.ui.switch_on { "On" } else { "Off" };
    let specimens = [
        (
            live,
            c.ui.switch_on,
            false,
            c.ui.state(id::SWITCH),
            id::SWITCH,
        ),
        ("Off", false, false, State::IDLE, id::SPECIMEN),
        ("Recording", true, true, State::IDLE, id::SPECIMEN + 1),
        ("On", true, false, State::DISABLED, id::SPECIMEN + 2),
    ];
    for (i, (label, on, recording, state, target)) in specimens.into_iter().enumerate() {
        let x = row.x + (w + c.t.px(scale::SPACE_1)) * i as i32;
        let switch = Switch {
            name: "Microphone",
            label,
            on,
            recording,
            target,
        };
        switch.draw(c.f, c.m, c.t, Rect::new(x, row.y, w, h), state);
    }
}

fn segment_index(target: u32) -> Option<usize> {
    (id::SEGMENT..id::SEGMENT + 3)
        .contains(&target)
        .then(|| (target - id::SEGMENT) as usize)
}

const MICROPHONES: [Choice<'static, u32>; 3] = [
    choice("Built-in microphone", id::OPTION),
    choice("USB microphone", id::OPTION + 1),
    choice("Line input", id::OPTION + 2),
];

pub fn inputs(c: &mut Canvas<'_>) {
    c.heading("Field");
    let row = c.row(5.0);
    let [first, second] = c.columns::<2>(row);
    let name = Field {
        label: Some("Take name"),
        name: "Take name",
        value: "Interview",
        placeholder: "",
        search: false,
        caret: Some(9),
        target: id::SPECIMEN,
    };
    name.draw(c.f, c.m, c.t, first, State::FOCUSED);
    let search = Field {
        label: Some("Search"),
        name: "Search takes",
        value: "",
        placeholder: "Search takes",
        search: true,
        caret: None,
        target: id::SPECIMEN + 1,
    };
    search.draw(c.f, c.m, c.t, second, c.ui.state(id::SPECIMEN + 1));
    c.heading("Slider: click or drag");
    let row = c.row(3.0);
    volume_slider(c.ui.volume, &c.ui.volume_text).draw(c.f, c.m, c.t, row, c.ui.state(id::SLIDER));
    c.heading("Select");
    let row = c.row(5.0);
    let select = Select {
        label: Some("Microphone"),
        name: "Microphone",
        options: &MICROPHONES,
        selected: c.ui.option,
        open: c.ui.select_open,
        hover: c
            .ui
            .hover
            .and_then(|h| h.checked_sub(id::OPTION))
            .map(|i| i as usize),
        target: id::SELECT,
    };
    let spot = Rect::new(row.x, row.y, c.t.rem(24.0), select.height(c.t));
    select.draw(c.f, c.m, c.t, spot, c.ui.state(id::SELECT));
}

/// The slider of the inputs page, also used to find what a drag means.
pub fn volume_slider(volume: u8, text: &str) -> Slider<'_, u32> {
    Slider {
        label: "Volume",
        value: f32::from(volume) / 100.0,
        value_text: text,
        widest: "100 %",
        target: id::SLIDER,
    }
}
