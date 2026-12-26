use skald_core::{
    input::{Bits, Device, Finger, Input, Touch},
    settings::Settings,
};
use std::collections::BTreeSet;

const CLICK: &str = "MouseLeft";
const ON: [&str; 2] = ["skip", "menu_ok"];

#[derive(Default)]
pub struct Keys {
    held: BTreeSet<String>,
    taps: BTreeSet<String>,
    at: [f32; 2],
    wheel: f32,
    finger: Option<Finger>,
    pub touch: Touch,
}
impl Keys {
    pub fn press(&mut self, name: &str, down: bool) {
        if down {
            self.taps.insert(name.into());
            self.held.insert(name.into());
        } else {
            self.held.remove(name);
        }
    }
    pub fn point(&mut self, at: [f32; 2]) {
        self.at = at;
    }
    pub fn scroll(&mut self, by: f32) {
        self.wheel += by;
    }
    pub fn finger(&mut self, at: [f32; 2], cursor: bool, menu: bool) {
        self.at = at;
        match &mut self.finger {
            Some(f) => {
                self.wheel += f.moves(at.into(), menu);
                if f.drags() {
                    self.press(CLICK, true);
                }
            }
            None if cursor => self.finger = Some(Finger::new(at.into())),
            None => ON.iter().for_each(|n| self.touch.press(n, true)),
        }
    }
    pub fn lift(&mut self) {
        if self.finger.take().is_some_and(|f| f.is_tap()) {
            self.taps.insert(CLICK.into());
        }
        self.held.remove(CLICK);
        ON.iter().for_each(|n| self.touch.press(n, false));
    }
    pub fn clear(&mut self) {
        let mut touch = std::mem::take(&mut self.touch);
        touch.let_go();
        *self = Self { at: self.at, touch, ..Default::default() };
    }
    pub fn take(&mut self, dt: f32, s: &Settings, cursor: bool) -> Input {
        let mut i = Input { dt, wheel: std::mem::take(&mut self.wheel), ..Default::default() };
        let taps = std::mem::take(&mut self.taps);
        for (k, a) in s.actions.list.iter().enumerate() {
            if s.bound(a, Device::Keys).iter().any(|n| self.held.contains(n) || taps.contains(n)) {
                i.down |= (1 as Bits) << k;
                if let Some(p) = s.actions.pull(&a.name) {
                    i.pull[p] = 1.0;
                }
            }
        }
        let held = |name: &str| {
            let mut all = s.actions.list.iter().filter(|a| a.name == name);
            all.any(|a| s.bound(a, Device::Keys).iter().any(|n| self.held.contains(n))) as i32 as f32
        };
        i.mv = [held("right") - held("left"), held("up") - held("down")].into();
        i.mv = i.mv.clamp_length_max(1.0);
        i.at = cursor.then(|| self.at.into());
        self.touch.fill(&mut i, &s.actions);
        i
    }
}
