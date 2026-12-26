use super::desk::Desk;
use crate::keys::Keys;
use anyhow::Result;
use glam::Vec2;
use skald_core::input::Input;
use skald_editor::egui::{Pos2, Rect, pos2};
use winit::{
    event::{ElementState, MouseScrollDelta, WindowEvent},
    keyboard::{KeyCode, ModifiersState, PhysicalKey},
};

#[derive(Default)]
pub struct Pad {
    keys: Keys,
    held: ModifiersState,
    pub cursor: bool,
    at: Pos2,
    scale: f32,
    view: Option<Rect>,
    shares: bool,
}
impl Pad {
    pub fn clear(&mut self) {
        self.keys.clear();
    }
    pub fn moved(&mut self, d: (f64, f64)) {
        if !self.cursor {
            self.keys.moved(d.0, d.1);
        }
    }
    pub fn holds(&mut self, held: ModifiersState) {
        self.held = held;
    }
    fn ctrl(&self) -> bool {
        self.held.control_key()
    }
    pub fn event(&mut self, e: &WindowEvent, captured: &mut bool) -> bool {
        match e {
            WindowEvent::KeyboardInput { event, .. } => {
                let PhysicalKey::Code(k) = event.physical_key else { return true };
                let down = event.state == ElementState::Pressed;
                let play = matches!(k, KeyCode::F5 | KeyCode::F6 | KeyCode::F7) || k == KeyCode::KeyP && self.ctrl();
                if down && (play || k == KeyCode::F1 && self.held.shift_key()) {
                    *captured = false;
                    self.clear();
                    return k == KeyCode::F1;
                }
                let held = self.ctrl() || self.held.alt_key();
                if down && self.shares && held && !is_modifier(k) {
                    return false;
                }
                if k == KeyCode::F9 {
                    return false;
                }
                if !event.repeat {
                    self.keys.key(k, down);
                }
                down
            }
            WindowEvent::MouseInput { state, button, .. } => {
                let down = *state == ElementState::Pressed;
                if down && self.cursor && self.view.is_some_and(|v| !v.contains(self.at)) {
                    *captured = false;
                    self.clear();
                    return false;
                }
                self.keys.button(*button, down);
                true
            }
            WindowEvent::MouseWheel { delta, .. } => {
                self.keys.scrolled(match delta {
                    MouseScrollDelta::LineDelta(_, y) => *y,
                    MouseScrollDelta::PixelDelta(p) => p.y as f32 / 60.0,
                });
                true
            }
            WindowEvent::CursorMoved { position: p, .. } => {
                let k = self.scale.max(0.1);
                self.at = pos2(p.x as f32 / k, p.y as f32 / k);
                if let Some(v) = self.view {
                    let at = (self.at - v.min) * (1080.0 / v.height().max(1.0));
                    self.keys.pointed(Vec2::new(at.x, at.y));
                }
                !self.cursor
            }
            _ => false,
        }
    }
    pub fn take(&mut self, dt: f32, d: &mut Desk, scale: f32) -> Result<Input> {
        let dt = dt.clamp(1.0 / 500.0, 1.0 / 20.0);
        let idle = Input { dt, ..Default::default() };
        let play = &d.shell.ed.play;
        (self.scale, self.view) = (scale, play.screen.at.map(|_| play.screen.rect));
        self.shares = d.shell.ed.prefs.play_shortcuts;
        let captured = play.captured;
        let Some(s) = d.game.as_mut().filter(|_| captured) else {
            self.cursor = false;
            return Ok(idle);
        };
        let w = s.e.game.world.clone();
        self.keys.serve(&mut w.borrow_mut().desk);
        self.cursor = w.borrow().desk.cursor;
        let i = self.keys.take(dt, &s.e.a.desk.settings, self.cursor);
        if let Some(k) = self.keys.heard.take() {
            s.e.game.eval(&format!("settings:_hear({k:?})"))?;
        }
        Ok(i)
    }
}
fn is_modifier(k: KeyCode) -> bool {
    use KeyCode::{AltLeft, AltRight, ControlLeft, ControlRight, ShiftLeft, ShiftRight, SuperLeft, SuperRight};
    matches!(k, AltLeft | AltRight | ControlLeft | ControlRight | ShiftLeft | ShiftRight | SuperLeft | SuperRight)
}
