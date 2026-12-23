//! Tasten und Maus, solange das Spiel im Editor sie hat. Umschalt+F1 gibt sie frei.
use crate::keys::Keys;
use skald_core::input::Input;
use winit::{
    event::{ElementState, WindowEvent},
    keyboard::{KeyCode, PhysicalKey},
};

pub struct Pad {
    keys: Keys,
    shift: bool,
}
impl Pad {
    pub fn new() -> Self {
        Self { keys: Keys::new(), shift: false }
    }
    pub fn clear(&mut self) {
        self.keys.clear();
    }
    pub fn moved(&mut self, d: (f64, f64)) {
        self.keys.moved(d.0, d.1);
    }
    /// Rückgabe: gehört dem Spiel, der Editor sieht es nicht
    pub fn event(&mut self, e: &WindowEvent, captured: &mut bool) -> bool {
        match e {
            WindowEvent::KeyboardInput { event, .. } => {
                let PhysicalKey::Code(k) = event.physical_key else { return true };
                let down = event.state == ElementState::Pressed;
                if matches!(k, KeyCode::ShiftLeft | KeyCode::ShiftRight) {
                    self.shift = down;
                }
                // Die Tasten zum Anhalten und Beenden bleiben beim Editor
                if matches!(k, KeyCode::F5 | KeyCode::F6 | KeyCode::F7) || k == KeyCode::F1 && self.shift {
                    *captured = false;
                    self.clear();
                    return k == KeyCode::F1;
                }
                if !event.repeat {
                    self.keys.key(k, down);
                }
                true
            }
            WindowEvent::MouseInput { state, button, .. } => {
                self.keys.button(*button, *state == ElementState::Pressed);
                true
            }
            WindowEvent::CursorMoved { .. } | WindowEvent::MouseWheel { .. } => true,
            _ => false,
        }
    }
    pub fn take(&mut self, dt: f32, captured: bool) -> Input {
        let i = self.keys.take(dt.clamp(1.0 / 500.0, 1.0 / 20.0));
        if captured { i } else { Input { dt: i.dt, ..Default::default() } }
    }
}
