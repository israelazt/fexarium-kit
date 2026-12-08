//! The smallest app: a window, the kit's frame and one text. It paints only when asked to.
use fx_ui::{draw::*, shell::*, tokens::Theme, tokens::TITLE};
use fx_win::Painter;
use winit::event_loop::{ActiveEventLoop, ControlFlow, EventLoop};
use winit::raw_window_handle::{HasWindowHandle, RawWindowHandle};
use winit::{application::ApplicationHandler, event::WindowEvent, window::*};

#[rustfmt::skip]
fn parts(shown: bool) -> Parts { Parts { header: shown, status_bar: shown, ..Parts::default() } }

#[derive(Default)]
struct App(Option<(Window, Painter)>, Frame<()>);

fn open(events: &ActiveEventLoop) -> Option<(Window, Painter)> {
    let window = events.create_window(Window::default_attributes()).ok()?;
    let RawWindowHandle::Win32(raw) = window.window_handle().ok()?.as_raw() else {
        return None;
    };
    let size = window.inner_size();
    let painter = Painter::for_window(raw.hwnd.get(), size.width, size.height, None).ok()?;
    Some((window, painter))
}

fn view(out: &mut Frame<()>, window: &Window) -> Theme {
    let theme = Theme::dark(window.scale_factor() as f32);
    let size = window.inner_size();
    let area = Rect::new(0, 0, size.width as i32, size.height as i32);
    // `Parts` says which pieces the window has: here, a header and a status bar.
    let slots = frame(area, &theme, parts(true));
    out.clear();
    out.list.fill(slots.header, theme.palette.panel);
    out.list.fill(slots.status, theme.palette.panel);
    let run = TextRun::new(theme.font(TITLE), theme.palette.text);
    out.list.text(slots.body, "Hello, Arena", run.center());
    theme
}

impl ApplicationHandler for App {
    fn resumed(&mut self, events: &ActiveEventLoop) {
        self.0 = open(events);
    }

    fn window_event(&mut self, events: &ActiveEventLoop, _: WindowId, event: WindowEvent) {
        let Some((window, painter)) = &mut self.0 else {
            return events.exit();
        };
        match event {
            WindowEvent::CloseRequested => events.exit(),
            WindowEvent::Resized(s) if painter.resize(s.width, s.height).is_ok() => {}
            WindowEvent::RedrawRequested => {
                let theme = view(&mut self.1, window);
                let shown = painter.present(&self.1.list, theme.palette.background);
                if shown.is_err() {
                    events.exit();
                }
            }
            _ => {}
        }
    }
}

fn main() -> Result<(), winit::error::EventLoopError> {
    let events = EventLoop::new()?;
    events.set_control_flow(ControlFlow::Wait);
    events.run_app(&mut App::default())
}
