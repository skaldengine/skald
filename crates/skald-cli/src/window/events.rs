//! Ereignisse des Betriebssystems: Tasten, Maus, Fokus, Schließen.
use super::app::{App, State};
use winit::{
    application::ApplicationHandler,
    event::{DeviceEvent, DeviceId, ElementState, MouseScrollDelta, WindowEvent},
    event_loop::ActiveEventLoop,
    keyboard::{KeyCode, PhysicalKey},
    window::{CursorGrabMode, WindowId},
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
        // Das Spiel darf etwas dazu tun, etwa seine Pause öffnen
        if let Some(s) = self.session() {
            let _ = s.e.game.eval(&format!("emit('focus', {{ on = {on} }})"));
        }
        if !on {
            self.keys.clear();
            self.grab(false);
        } else {
            // Unterdessen kann die Tastatur gewechselt oder ein Kopfhörer eingesteckt worden sein
            self.survey = true;
            self.ask_for_outputs();
        }
    }
    /// Tasten, die nicht dem Spiel gehören: Vollbild, Maus frei, Anzeige, Pause
    fn hotkey(&mut self, k: KeyCode) {
        match (k, &mut self.state) {
            (KeyCode::F11, _) => {
                let full = self.window.as_ref().is_some_and(|w| w.fullscreen().is_some());
                let mode = if full { "window" } else { "borderless" };
                // Über das Skript, damit es gespeichert wird und im Menü steht
                if let Some(s) = self.session() {
                    let _ = s.e.game.eval(&format!("settings:set('display.mode', '{mode}')"));
                }
                (self.o.mode, self.survey) = (None, true);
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
                let cursor = self.session().is_some_and(|s| s.e.game.world.borrow().desk.cursor);
                if down && !self.grabbed && !cursor && self.running() {
                    self.grab(true);
                } else {
                    self.keys.button(button, down);
                }
            }
            WindowEvent::CursorMoved { position: p, .. } => {
                let h = self.window.as_ref().map_or(1080, |w| w.inner_size().height.max(1)) as f64;
                self.keys.pointed(glam::Vec2::new((p.x * 1080.0 / h) as f32, (p.y * 1080.0 / h) as f32));
            }
            WindowEvent::MouseWheel { delta, .. } => self.keys.scrolled(match delta {
                MouseScrollDelta::LineDelta(_, y) => y,
                MouseScrollDelta::PixelDelta(p) => p.y as f32 / 60.0,
            }),
            WindowEvent::KeyboardInput { event, .. } if !event.repeat => {
                let PhysicalKey::Code(k) = event.physical_key else { return };
                let down = event.state == ElementState::Pressed;
                if down {
                    self.survey |= crate::keys::learn(&event);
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
