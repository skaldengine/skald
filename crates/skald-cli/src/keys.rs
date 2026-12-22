//! Tastatur, Maus und Controller zu Spieleingaben machen.
use gilrs::{Axis, Button, Gilrs};
use glam::Vec2;
use skald_core::input::Input;
use std::collections::HashSet;
use winit::{event::MouseButton, keyboard::KeyCode as K};

const KEYS: [(K, &str); 27] = [
    (K::Space, "dodge"),
    (K::KeyQ, "lock"),
    (K::KeyE, "use"),
    (K::KeyR, "heal"),
    (K::KeyF, "block"),
    (K::ShiftLeft, "sprint"),
    (K::ShiftRight, "sprint"),
    (K::AltLeft, "walk"),
    (K::ControlLeft, "jump"),
    (K::Escape, "pause"),
    (K::KeyP, "pause"),
    (K::Space, "skip"),
    (K::Enter, "skip"),
    (K::Enter, "use"),
    (K::NumpadEnter, "use"),
    (K::KeyJ, "attack"),
    (K::KeyK, "heavy"),
    (K::KeyA, "left"),
    (K::KeyD, "right"),
    (K::KeyW, "up"),
    (K::KeyS, "down"),
    (K::ArrowLeft, "left"),
    (K::ArrowRight, "right"),
    (K::ArrowUp, "up"),
    (K::ArrowDown, "down"),
    (K::Tab, "lock"),
    (K::KeyH, "heal"),
];
const MOUSE: [(MouseButton, &str); 5] = [
    (MouseButton::Left, "attack"),
    (MouseButton::Right, "heavy"),
    (MouseButton::Middle, "lock"),
    (MouseButton::Back, "dodge"),
    (MouseButton::Forward, "heal"),
];
const PAD: [(Button, &str); 17] = [
    (Button::West, "attack"),
    (Button::North, "heavy"),
    (Button::RightTrigger, "attack"),
    (Button::RightTrigger2, "heavy"),
    (Button::East, "dodge"),
    (Button::South, "jump"),
    (Button::South, "use"),
    (Button::South, "skip"),
    (Button::RightThumb, "lock"),
    (Button::LeftThumb, "sprint"),
    (Button::LeftTrigger, "block"),
    (Button::LeftTrigger2, "sprint"),
    (Button::Start, "pause"),
    (Button::DPadUp, "up"),
    (Button::DPadDown, "down"),
    (Button::DPadLeft, "left"),
    (Button::DPadRight, "right"),
];

pub struct Keys {
    held: HashSet<K>,
    buttons: HashSet<MouseButton>,
    /// Kurze Drücker, die zwischen zwei Bildern anfangen und enden
    taps: u16,
    mouse: Vec2,
    pads: Option<Gilrs>,
    pad: bool,
    /// Grad je Mauspunkt
    pub speed: f32,
}
impl Keys {
    pub fn new() -> Self {
        let pads = Gilrs::new().map_err(|e| log::warn!("Gamepads are not available: {e}")).ok();
        Self {
            held: HashSet::new(),
            buttons: HashSet::new(),
            taps: 0,
            mouse: Vec2::ZERO,
            pads,
            pad: false,
            speed: 0.075,
        }
    }
    pub fn key(&mut self, k: K, down: bool) {
        self.pad = false;
        if down {
            self.held.insert(k);
            KEYS.iter().filter(|x| x.0 == k).for_each(|x| self.taps |= Input::action(x.1).unwrap());
        } else {
            self.held.remove(&k);
        }
    }
    pub fn button(&mut self, b: MouseButton, down: bool) {
        self.pad = false;
        if down {
            self.buttons.insert(b);
            MOUSE.iter().filter(|x| x.0 == b).for_each(|x| self.taps |= Input::action(x.1).unwrap());
        } else {
            self.buttons.remove(&b);
        }
    }
    pub fn moved(&mut self, x: f64, y: f64) {
        self.mouse += Vec2::new(x as f32, y as f32);
    }
    pub fn clear(&mut self) {
        self.held.clear();
        self.buttons.clear();
        self.taps = 0;
        self.mouse = Vec2::ZERO;
    }
    /// Eingabe für ein Bild abholen.
    pub fn take(&mut self, dt: f32) -> Input {
        let mut i = Input {
            dt,
            down: std::mem::take(&mut self.taps),
            look: std::mem::take(&mut self.mouse) * self.speed,
            ..Default::default()
        };
        KEYS.iter().filter(|x| self.held.contains(&x.0)).for_each(|x| i.set(x.1));
        MOUSE.iter().filter(|x| self.buttons.contains(&x.0)).for_each(|x| i.set(x.1));
        let ax = |a, b| self.held.contains(&a) as i32 as f32 - self.held.contains(&b) as i32 as f32;
        i.mv = Vec2::new(
            ax(K::KeyD, K::KeyA) + ax(K::ArrowRight, K::ArrowLeft),
            ax(K::KeyW, K::KeyS) + ax(K::ArrowUp, K::ArrowDown),
        )
        .clamp_length_max(1.0);
        if let Some(g) = &mut self.pads {
            while let Some(e) = g.next_event() {
                if let gilrs::EventType::ButtonPressed(b, _) = e.event {
                    self.pad = true;
                    PAD.iter().filter(|x| x.0 == b).for_each(|x| i.set(x.1));
                }
            }
            for (_, p) in g.gamepads() {
                PAD.iter().filter(|x| p.is_pressed(x.0)).for_each(|x| i.set(x.1));
                // Runde Totzone, danach weich ansteigend
                let stick = |x, y| {
                    let v = Vec2::new(p.value(x), p.value(y));
                    let l = v.length();
                    if l < 0.16 { Vec2::ZERO } else { v / l * ((l - 0.16) / 0.8).min(1.0) }
                };
                let (l, r) = (stick(Axis::LeftStickX, Axis::LeftStickY), stick(Axis::RightStickX, Axis::RightStickY));
                if l != Vec2::ZERO || r != Vec2::ZERO {
                    self.pad = true;
                }
                if l != Vec2::ZERO {
                    i.mv = l;
                }
                i.look += Vec2::new(r.x, -r.y * 0.7) * r.length() * 190.0 * dt;
            }
        }
        i.pad = self.pad;
        i
    }
}
