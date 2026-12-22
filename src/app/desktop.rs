use super::*;
use std::{sync::Arc, time::Instant};
use winit::{
    application::ApplicationHandler,
    dpi::PhysicalSize,
    event::{DeviceEvent, DeviceId, ElementState, MouseScrollDelta, WindowEvent},
    event_loop::{ActiveEventLoop, ControlFlow, EventLoop},
    keyboard::PhysicalKey,
    window::{CursorGrabMode, Fullscreen, Window, WindowId},
};

// Reserve room for native borders, the title bar and desktop panels. Keep
// an integral 16:9 viewport unless the player supplied an explicit size.
fn initial_size(requested: Option<(u32, u32)>, display: Option<(PhysicalSize<u32>, f64)>) -> (u32, u32) {
    if let Some(exact) = requested {
        return exact;
    }
    let Some((screen, scale)) = display else { return (1440, 810) };
    let width = screen.width.saturating_sub((48. * scale).ceil() as u32);
    let height = screen.height.saturating_sub((100. * scale).ceil() as u32);
    let unit = (width / 16).min(height / 9).clamp(50, 90);
    (16 * unit, 9 * unit)
}
pub fn run(size: Option<(u32, u32)>, silent: bool, windowed: bool, scale: Option<u32>) -> Result<(), String> {
    let event_loop = EventLoop::new().map_err(|e| e.to_string())?;
    event_loop.set_control_flow(ControlFlow::Wait);
    let mut app = App { state: None, error: None, size, silent, windowed, scale };
    event_loop.run_app(&mut app).map_err(|e| e.to_string())?;
    match app.error {
        Some(e) => Err(e),
        None => Ok(()),
    }
}
struct App {
    state: Option<Desktop>,
    error: Option<String>,
    size: Option<(u32, u32)>,
    silent: bool,
    windowed: bool,
    scale: Option<u32>,
}
struct Desktop {
    state: State,
    window: Arc<Window>,
    last: Instant,
    grabbed: bool,
    minimized: bool,
}
impl Desktop {
    fn new(
        event_loop: &ActiveEventLoop,
        size: Option<(u32, u32)>,
        silent: bool,
        windowed: bool,
        scale: Option<u32>,
    ) -> Result<Self, String> {
        let dir = save::location();
        let mut settings = save::read_settings(&dir);
        if windowed {
            settings.fullscreen = false;
        }
        if let Some(scale) = scale {
            settings.render_scale = scale;
        }
        let screen = event_loop.primary_monitor().or_else(|| event_loop.available_monitors().next());
        let size = initial_size(size, screen.map(|s| (s.size(), s.scale_factor())));
        let mut attr = Window::default_attributes()
            .with_title("Darkpole  •  The Hollow King")
            .with_inner_size(PhysicalSize::new(size.0, size.1))
            .with_min_inner_size(PhysicalSize::new(800, 450))
            .with_window_icon(icon());
        if settings.fullscreen {
            attr = attr.with_fullscreen(Some(Fullscreen::Borderless(None)));
        }
        let window = Arc::new(event_loop.create_window(attr).map_err(|e| e.to_string())?);
        let world = World::new();
        let size = window.inner_size();
        let gpu = pollster::block_on(Renderer::new(
            Some(window.clone()),
            &world,
            size.width.max(1),
            size.height.max(1),
            settings.render_scale,
        ))?;
        let audio =
            if silent { None } else { Audio::new().map_err(|e| eprintln!("Audio unavailable. {e}")).ok() };
        let now = Instant::now();
        window.request_redraw();
        Ok(Self {
            window,
            state: State::new(world, gpu, settings, dir, audio),
            last: now,
            grabbed: false,
            minimized: false,
        })
    }
    fn cursor(&mut self) {
        let active = self.state.ui.page == Page::Play && self.state.focused;
        if self.grabbed == active {
            return;
        }
        if active {
            if let Err(e) = self
                .window
                .set_cursor_grab(CursorGrabMode::Locked)
                .or_else(|_| self.window.set_cursor_grab(CursorGrabMode::Confined))
            {
                eprintln!("Mouse capture unavailable. {e}");
            }
        } else {
            let _ = self.window.set_cursor_grab(CursorGrabMode::None);
        }
        self.window.set_cursor_visible(!active);
        self.grabbed = active;
        self.state.input.release();
    }
    fn close(&mut self, event_loop: &ActiveEventLoop) {
        self.state.checkpoint();
        self.state.focused = false;
        self.cursor();
        event_loop.exit();
    }
    fn draw(&mut self, event_loop: &ActiveEventLoop) {
        let now = Instant::now();
        let elapsed = now.duration_since(self.last).as_secs_f32();
        self.last = now;
        if let Err(e) = self.state.frame(elapsed) {
            eprintln!("Rendering failed. {e}");
            self.close(event_loop);
            return;
        }
        if self.state.ui.quit {
            self.close(event_loop);
            return;
        }
        let fullscreen = self.state.settings.fullscreen;
        if fullscreen != self.window.fullscreen().is_some() {
            self.window.set_fullscreen(fullscreen.then_some(Fullscreen::Borderless(None)));
        }
        self.cursor();
        if !self.minimized && self.state.focused {
            self.window.request_redraw();
        }
    }
}
impl ApplicationHandler for App {
    fn resumed(&mut self, event_loop: &ActiveEventLoop) {
        if self.state.is_none() {
            match Desktop::new(event_loop, self.size, self.silent, self.windowed, self.scale) {
                Ok(state) => self.state = Some(state),
                Err(e) => {
                    self.error = Some(e);
                    event_loop.exit();
                }
            }
        }
    }
    fn window_event(&mut self, event_loop: &ActiveEventLoop, _window_id: WindowId, event: WindowEvent) {
        let Some(desktop) = self.state.as_mut() else { return };
        let input = &mut desktop.state.input;
        match event {
            WindowEvent::CloseRequested => desktop.close(event_loop),
            WindowEvent::Focused(f) => {
                desktop.state.focus(f);
                desktop.cursor();
                desktop.last = Instant::now();
                desktop.window.request_redraw();
            }
            WindowEvent::Resized(size) => {
                desktop.minimized = size.width == 0 || size.height == 0;
                if !desktop.minimized {
                    desktop.state.gpu.resize(size.width, size.height);
                    desktop.window.request_redraw();
                }
            }
            WindowEvent::Occluded(hidden) => {
                desktop.minimized = hidden;
                if !hidden {
                    desktop.window.request_redraw();
                }
            }
            WindowEvent::KeyboardInput { event, .. } => {
                if let PhysicalKey::Code(k) = event.physical_key {
                    input.key(k, event.state == ElementState::Pressed, event.repeat);
                }
            }
            WindowEvent::CursorMoved { position, .. } => {
                input.cursor(vec2(position.x as f32, position.y as f32));
            }
            WindowEvent::MouseInput { button, state: s, .. } => {
                input.button(button, s == ElementState::Pressed);
            }
            WindowEvent::MouseWheel { delta, .. } => {
                let y = match delta {
                    MouseScrollDelta::LineDelta(_, y) => y,
                    MouseScrollDelta::PixelDelta(d) => d.y as f32,
                };
                if y != 0. {
                    input.commands.pointer.scroll = -y.signum() as i32;
                }
            }
            WindowEvent::RedrawRequested if !desktop.minimized => {
                desktop.draw(event_loop);
            }
            _ => (),
        }
    }
    fn device_event(&mut self, _: &ActiveEventLoop, _: DeviceId, event: DeviceEvent) {
        if let Some(desktop) = &mut self.state
            && desktop.grabbed
            && let DeviceEvent::MouseMotion { delta: (dx, dy) } = event
        {
            desktop.state.input.motion += vec2(dx as f32, dy as f32);
        }
    }
}

fn icon() -> Option<winit::window::Icon> {
    winit::window::Icon::from_rgba(crate::icon::pixels(64), 64, 64).ok()
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn default_window_reserves_space_on_small_desktops() {
        for (x, y, dpi) in
            [(1280, 720, 1.), (1366, 768, 1.25), (1024, 768, 1.), (1600, 900, 1.5), (1920, 1080, 1.)]
        {
            let display = Some((PhysicalSize::new(x, y), dpi));
            let (width, height) = initial_size(None, display);
            assert_eq!(width * 9, height * 16);
            assert!(width + 48 <= x && height + (100. * dpi) as u32 <= y);
            assert_eq!(initial_size(Some((x, y)), display), (x, y));
        }
        assert_eq!(initial_size(None, Some((PhysicalSize::new(1920, 1080), 1.))), (1440, 810));
        assert_eq!(initial_size(None, Some((PhysicalSize::new(800, 480), 1.))), (800, 450));
        assert_eq!(initial_size(None, None), (1440, 810));
    }
}
