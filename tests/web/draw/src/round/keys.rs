use skald_core::{
    input::{Bits, Device, Input},
    settings::Settings,
};
use std::collections::BTreeSet;

#[derive(Default)]
pub struct Keys {
    held: BTreeSet<String>,
    taps: BTreeSet<String>,
    at: [f32; 2],
    wheel: f32,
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
    pub fn clear(&mut self) {
        *self = Self { at: self.at, ..Default::default() };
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
        i
    }
}
