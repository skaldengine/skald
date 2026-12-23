//! Ereignisse des Betriebssystems: Tasten, Maus, Fokus, Schließen.
use super::app::{App, State};
use winit::{
    application::ApplicationHandler,
    event::{DeviceEvent, DeviceId, ElementState, WindowEvent},
    event_loop::ActiveEventLoop,
    keyboard::{KeyCode, PhysicalKey},
    window::{CursorGrabMode, Fullscreen, WindowId},
};

impl App {
    fn running(&self) -> bool {
        matches!(self.state, Some(State::Running(_)))
    }
    /// Maus einfangen oder freigeben
    pub(super) fn grab(&mut self, on: bool) {
        let Some(w) = &self.window else { return };
        if on == self.grabbed {
            return;
        }
        let ok = if on {
            w.set_cursor_grab(CursorGrabMode::Locked).or_else(|_| w.set_cursor_grab(CursorGrabMode::Confined))
        } else {
            w.set_cursor_grab(CursorGrabMode::None)
        };
        self.grabbed = on && ok.is_ok();
        w.set_cursor_visible(!self.grabbed);
    }
    fn focus(&mut self, on: bool) {
        self.focused = on;
        if !on {
            self.keys.clear();
            self.grab(false);
        } else if !self.o.dev && self.running() {
            self.grab(true);
        }
    }
    /// Tasten, die nicht dem Spiel gehören: Vollbild, Maus frei, Anzeige, Pause
    fn hotkey(&mut self, k: KeyCode) {
        match (k, &mut self.state) {
            (KeyCode::F11, _) => {
                if let Some(w) = &self.window {
                    let full = w.fullscreen().is_some();
                    w.set_fullscreen(if full { None } else { Some(Fullscreen::Borderless(None)) });
                }
            }
            (KeyCode::Escape, _) if self.o.dev => self.grab(false),
            (KeyCode::F1, Some(State::Running(s))) => s.overlay = (s.overlay + 1) % 3,
            (KeyCode::F2, Some(State::Running(s))) if self.o.dev => s.paused = !s.paused,
            _ => {}
        }
    }
}

impl ApplicationHandler for App {
    fn resumed(&mut self, el: &ActiveEventLoop) {
        if self.window.is_none()
            && let Err(e) = self.open(el)
        {
            self.result = Err(e);
            el.exit();
        }
    }
    fn window_event(&mut self, el: &ActiveEventLoop, _: WindowId, e: WindowEvent) {
        match e {
            WindowEvent::CloseRequested => el.exit(),
            WindowEvent::Focused(f) => self.focus(f),
            WindowEvent::MouseInput { state, button, .. } => {
                let down = state == ElementState::Pressed;
                // Der erste Klick fängt nur die Maus ein
                if down && !self.grabbed && self.running() {
                    self.grab(true);
                } else {
                    self.keys.button(button, down);
                }
            }
            WindowEvent::KeyboardInput { event, .. } if !event.repeat => {
                let PhysicalKey::Code(k) = event.physical_key else { return };
                let down = event.state == ElementState::Pressed;
                if down {
                    self.hotkey(k);
                }
                self.keys.key(k, down);
            }
            _ => {}
        }
    }
    fn device_event(&mut self, _: &ActiveEventLoop, _: DeviceId, e: DeviceEvent) {
        if let DeviceEvent::MouseMotion { delta } = e
            && self.grabbed
        {
            self.keys.moved(delta.0, delta.1);
        }
    }
    fn about_to_wait(&mut self, el: &ActiveEventLoop) {
        if let Err(e) = self.frame(el).and_then(|_| self.rest()) {
            self.result = Err(e);
            el.exit();
        }
    }
}
