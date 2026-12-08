//! The gallery in a window with its own title bar. It paints only when something changes.

use std::time::{Duration, Instant};

use fx_gallery::pages::{self, id, Ui};
use fx_gallery::say;
use fx_ui::arena::{value_at, FocusKey, FocusRing, Toast};
use fx_ui::draw::{hit_at, Frame, Rect};
use fx_ui::shell::{frame as shell_frame, hit_zone, Edge, Parts, Zone};
use fx_ui::tokens::Theme;
use fx_win::{Painted, Painter};
use winit::application::ApplicationHandler;
use winit::dpi::{LogicalSize, PhysicalPosition};
use winit::event::{ElementState, MouseButton, WindowEvent};
use winit::event_loop::{ActiveEventLoop, ControlFlow, EventLoop};
use winit::keyboard::{Key, NamedKey};
use winit::raw_window_handle::{HasWindowHandle, RawWindowHandle};
#[cfg(windows)]
use winit::window::Icon;
use winit::window::{CursorIcon, ResizeDirection, Window, WindowAttributes, WindowId};

use crate::Options;

/// The window and its painter, once the system lets us create them.
struct Screen {
    window: Window,
    painter: Painter,
}

struct Gallery {
    options: Options,
    screen: Option<Screen>,
    frame: Frame<u32>,
    ring: FocusRing,
    ui: Ui,
    cursor: (i32, i32),
    hover_since: Instant,
    dragging: bool,
    toast_until: Option<Instant>,
    wake_at: Option<Instant>,
    started: Instant,
    /// How long creating the painter took.
    painter_ready: Duration,
    painted: u32,
    failed: Option<String>,
}

fn handle(window: &Window) -> Result<isize, String> {
    match window.window_handle().map_err(|e| e.to_string())?.as_raw() {
        RawWindowHandle::Win32(handle) => Ok(handle.hwnd.get()),
        _ => Err("this gallery only has a Windows painter".to_string()),
    }
}

/// The icon `build.rs` put in the executable, for the taskbar and Alt+Tab.
#[cfg(windows)]
fn branded(attributes: WindowAttributes) -> WindowAttributes {
    use winit::dpi::PhysicalSize;
    use winit::platform::windows::{IconExtWindows, WindowAttributesExtWindows};
    // 32 px: up to that size the resource holds the simplified drawing.
    let icon = Icon::from_resource(1, Some(PhysicalSize::new(32, 32))).ok();
    attributes
        .with_window_icon(icon.clone())
        .with_taskbar_icon(icon)
}

#[cfg(not(windows))]
fn branded(attributes: WindowAttributes) -> WindowAttributes {
    attributes
}

const fn direction(edge: Edge) -> ResizeDirection {
    match edge {
        Edge::Left => ResizeDirection::West,
        Edge::Right => ResizeDirection::East,
        Edge::Top => ResizeDirection::North,
        Edge::Bottom => ResizeDirection::South,
        Edge::TopLeft => ResizeDirection::NorthWest,
        Edge::TopRight => ResizeDirection::NorthEast,
        Edge::BottomLeft => ResizeDirection::SouthWest,
        Edge::BottomRight => ResizeDirection::SouthEast,
    }
}

impl Gallery {
    fn open(&mut self, events: &ActiveEventLoop) -> Result<Screen, String> {
        let attributes = Window::default_attributes()
            .with_title("Fexarium Kit gallery")
            .with_decorations(false)
            .with_inner_size(LogicalSize::new(1280.0, 800.0))
            .with_min_inner_size(LogicalSize::new(960.0, 600.0));
        let attributes = branded(attributes);
        let window = events
            .create_window(attributes)
            .map_err(|e| e.to_string())?;
        let size = window.inner_size();
        self.started = Instant::now();
        let painter = Painter::for_window(
            handle(&window)?,
            size.width,
            size.height,
            Some(fx_gallery::ICONS),
        )?;
        self.painter_ready = self.started.elapsed();
        Ok(Screen { window, painter })
    }

    fn theme(&self) -> Result<Theme, String> {
        let window = self.screen.as_ref();
        let system = window.map_or(1.0, |s| s.window.scale_factor() as f32);
        let scale = self.options.scale.unwrap_or(system);
        let mut theme = self.options.theme(self.ui.light, scale)?;
        theme.reduced_motion = fx_win::reduced_motion();
        Ok(theme)
    }

    fn window_rect(&self) -> Rect {
        self.screen.as_ref().map_or(Rect::new(0, 0, 0, 0), |s| {
            let size = s.window.inner_size();
            Rect::new(0, 0, size.width as i32, size.height as i32)
        })
    }

    fn redraw(&mut self) -> Result<(), String> {
        let theme = self.theme()?;
        let window = self.window_rect();
        // The controls of the frame on screen are what the keyboard moves through.
        self.ring.begin_frame();
        for hit in &self.frame.hits {
            self.ring.state(hit.target, hit.area, "", false, true);
        }
        let focused = self.ring.focused_area();
        self.ui.focus = focused.and_then(|area| {
            let hit = self.frame.hits.iter().find(|h| h.area == area);
            hit.map(|h| h.target)
        });
        self.ui.hover_ms =
            u32::try_from(self.hover_since.elapsed().as_millis()).unwrap_or(u32::MAX);
        let Some(screen) = &mut self.screen else {
            return Ok(());
        };
        self.ui.maximized = screen.window.is_maximized();
        self.frame.clear();
        pages::build(&mut self.frame, &screen.painter, &theme, &self.ui, window);
        let painted = screen
            .painter
            .present(&self.frame.list, theme.palette.background)?;
        if painted == Painted::Drawn {
            self.painted += 1;
        }
        self.wake_at = self.frame.next_wake.map(|after| Instant::now() + after);
        Ok(())
    }

    fn request_redraw(&self) {
        if let Some(screen) = &self.screen {
            screen.window.request_redraw();
        }
    }

    fn zone(&self) -> Zone {
        let Ok(theme) = self.theme() else {
            return Zone::Content;
        };
        let parts = Parts {
            header: true,
            ..Parts::default()
        };
        let slots = shell_frame(self.window_rect(), &theme, parts);
        let (x, y) = self.cursor;
        match hit_zone(&slots, x, y) {
            Zone::Caption if hit_at(&self.frame.hits, x, y).is_some() => Zone::Content,
            zone => zone,
        }
    }

    fn pointer_moved(&mut self, position: PhysicalPosition<f64>) {
        self.cursor = (position.x as i32, position.y as i32);
        if let Some(screen) = &self.screen {
            let icon = match self.zone() {
                Zone::Resize(edge) => CursorIcon::from(direction(edge)),
                _ => CursorIcon::Default,
            };
            screen.window.set_cursor(icon);
        }
        let hover = hit_at(&self.frame.hits, self.cursor.0, self.cursor.1);
        if self.dragging {
            self.drag_slider();
        }
        if hover != self.ui.hover {
            self.ui.hover = hover;
            self.hover_since = Instant::now();
            self.request_redraw();
        }
    }

    fn drag_slider(&mut self) {
        let Ok(theme) = self.theme() else {
            return;
        };
        let Some(hit) = self.frame.hits.iter().find(|h| h.target == id::SLIDER) else {
            return;
        };
        // The hit area is the track plus half a handle at each side.
        let half = theme.rem(0.5);
        let value = value_at(hit.area.inset_x(half), self.cursor.0);
        self.ui.set_volume((value * 100.0).round() as u8);
        self.request_redraw();
    }

    fn press(&mut self, events: &ActiveEventLoop, target: u32) {
        let Some(screen) = &self.screen else {
            return;
        };
        match target {
            id::MINIMIZE => screen.window.set_minimized(true),
            id::MAXIMIZE => screen.window.set_maximized(!screen.window.is_maximized()),
            id::CLOSE => events.exit(),
            other => self.ui.press(other),
        }
        if self.ui.toast && self.toast_until.is_none() {
            self.toast_until = Some(Instant::now() + Toast::lifetime(false));
        }
        self.request_redraw();
    }

    fn mouse_down(&mut self, events: &ActiveEventLoop) {
        let zone = self.zone();
        let Some(screen) = &self.screen else {
            return;
        };
        let moved = match zone {
            Zone::Resize(edge) => screen.window.drag_resize_window(direction(edge)),
            Zone::Caption => screen.window.drag_window(),
            _ => {
                match hit_at(&self.frame.hits, self.cursor.0, self.cursor.1) {
                    Some(id::SLIDER) => {
                        self.dragging = true;
                        self.drag_slider();
                    }
                    Some(target) => self.press(events, target),
                    None => {}
                }
                Ok(())
            }
        };
        if let Err(error) = moved {
            say::error(error);
        }
    }

    fn key(&mut self, events: &ActiveEventLoop, key: &Key) {
        let focus_key = match key {
            Key::Named(NamedKey::F6) => FocusKey::Toggle,
            Key::Named(NamedKey::ArrowLeft) => FocusKey::Left,
            Key::Named(NamedKey::ArrowRight) => FocusKey::Right,
            Key::Named(NamedKey::ArrowUp) => FocusKey::Up,
            Key::Named(NamedKey::ArrowDown) => FocusKey::Down,
            Key::Named(NamedKey::Enter | NamedKey::Space) => FocusKey::Press,
            Key::Named(NamedKey::Escape) => FocusKey::Escape,
            _ => return,
        };
        if !self.ring.key(focus_key) {
            return;
        }
        if let Some(target) = self.ui.focus {
            if self.ring.take_press(target) {
                self.press(events, target);
            }
        }
        self.request_redraw();
        // The focus drawn is the one computed while building: build once more.
        if let Err(error) = self.redraw() {
            say::error(error);
        }
    }

    /// `--startup` and `--idle` end on their own.
    fn measure(&mut self, events: &ActiveEventLoop) {
        if self.options.startup && self.painted > 0 {
            let ms = |d: Duration| d.as_secs_f64() * 1000.0;
            let (total, painter) = (self.started.elapsed(), self.painter_ready);
            say::line(format_args!(
                "first frame after {:.1} ms: {:.1} ms creating the painter, {:.1} ms drawing",
                ms(total),
                ms(painter),
                ms(total.saturating_sub(painter))
            ));
            events.exit();
        }
    }
}

/// The first second of `--idle` lets the window settle; its frames are not counted.
const SETTLE: Duration = Duration::from_secs(1);

impl ApplicationHandler for Gallery {
    fn resumed(&mut self, events: &ActiveEventLoop) {
        match self.open(events) {
            Ok(screen) => {
                screen.window.request_redraw();
                self.screen = Some(screen);
            }
            Err(error) => {
                self.failed = Some(error);
                events.exit();
            }
        }
    }

    fn window_event(&mut self, events: &ActiveEventLoop, _: WindowId, event: WindowEvent) {
        match event {
            WindowEvent::CloseRequested => events.exit(),
            WindowEvent::Resized(size) => {
                if let Some(screen) = &mut self.screen {
                    if let Err(error) = screen.painter.resize(size.width, size.height) {
                        say::error(error);
                    }
                }
                self.request_redraw();
            }
            WindowEvent::ScaleFactorChanged { .. } => self.request_redraw(),
            WindowEvent::RedrawRequested => {
                if let Err(error) = self.redraw() {
                    self.failed = Some(error);
                    events.exit();
                }
                self.measure(events);
            }
            WindowEvent::CursorMoved { position, .. } => self.pointer_moved(position),
            WindowEvent::CursorLeft { .. } => {
                if self.ui.hover.take().is_some() {
                    self.request_redraw();
                }
            }
            WindowEvent::MouseInput {
                state,
                button: MouseButton::Left,
                ..
            } => match state {
                ElementState::Pressed => self.mouse_down(events),
                ElementState::Released => self.dragging = false,
            },
            WindowEvent::KeyboardInput { event, .. } if event.state.is_pressed() => {
                self.key(events, &event.logical_key);
            }
            _ => {}
        }
    }

    fn about_to_wait(&mut self, events: &ActiveEventLoop) {
        let now = Instant::now();
        if self.toast_until.is_some_and(|until| now >= until) {
            self.toast_until = None;
            self.ui.toast = false;
            self.request_redraw();
        }
        if self.wake_at.is_some_and(|at| now >= at) {
            self.wake_at = None;
            self.request_redraw();
        }
        let mut next = [self.wake_at, self.toast_until].into_iter().flatten().min();
        if let Some(seconds) = self.options.idle {
            let end = self.started + SETTLE + Duration::from_secs(seconds);
            if now >= end {
                events.exit();
            }
            if now < self.started + SETTLE {
                self.painted = 0;
                next = Some(self.started + SETTLE);
            } else {
                next = Some(next.map_or(end, |at| at.min(end)));
            }
        }
        events.set_control_flow(next.map_or(ControlFlow::Wait, ControlFlow::WaitUntil));
    }
}

/// Opens the window and runs until it closes.
pub fn run(options: Options) -> Result<(), String> {
    let mut ui = Ui::still(options.page);
    ui.light = options.light;
    let idle = options.idle;
    let mut gallery = Gallery {
        options,
        screen: None,
        frame: Frame::default(),
        ring: FocusRing::default(),
        ui,
        cursor: (-1, -1),
        hover_since: Instant::now(),
        dragging: false,
        toast_until: None,
        wake_at: None,
        started: Instant::now(),
        painter_ready: Duration::ZERO,
        painted: 0,
        failed: None,
    };
    let events = EventLoop::new().map_err(|e| e.to_string())?;
    events.run_app(&mut gallery).map_err(|e| e.to_string())?;
    if let Some(seconds) = idle {
        let frames = gallery.painted;
        say::line(format_args!(
            "{frames} frames painted in {seconds} s without input"
        ));
    }
    gallery.failed.map_or(Ok(()), Err)
}
