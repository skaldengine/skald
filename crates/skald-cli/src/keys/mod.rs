//! Tastatur, Maus und Controller zu Spieleingaben machen. Welche Taste was tut, sagen die Einstellungen.
mod names;
mod pads;
mod seats;

pub use names::{keyboard_names, learn};

use glam::Vec2;
use pads::Pads;
use skald_core::{
    input::{Bits, Device, Input},
    settings::{Desk, Saved, Settings},
};
use std::collections::HashSet;
use winit::{event::MouseButton, keyboard::KeyCode};

/// Eine Taste und das Bit ihrer Handlung
struct Bind {
    device: Device,
    key: String,
    bit: Bits,
    /// Platz in `Input::pull`
    pull: Option<usize>,
}
/// Aus den Einstellungen abgeleitet
#[derive(Default)]
struct Map {
    from: Option<Saved>,
    binds: Vec<Bind>,
    /// Handlungen, die einrasten statt gehalten zu werden
    toggles: Bits,
    /// Rennen endet, sobald die Figur steht
    sprint: Bits,
    /// links, rechts, vorn, hinten
    walk: [Bits; 4],
    /// Das Steuerkreuz geht mit, weil das Spiel es für nichts anderes braucht
    cross: bool,
    mouse: Vec2,
}
#[derive(Default)]
pub struct Keys {
    held: HashSet<String>,
    /// Kurze Drücker, die zwischen zwei Bildern anfangen und enden
    taps: HashSet<String>,
    mouse: Vec2,
    wheel: f32,
    /// Mauszeiger im Fenster, bei 1080 Zeilen
    at: Vec2,
    pads: Pads,
    pad: bool,
    map: Map,
    /// Eingerastete Handlungen und was im letzten Bild gedrückt war
    latched: Bits,
    before: Bits,
    /// Auf die nächste Taste dieses Geräts wird gewartet
    listen: Option<Device>,
    /// Das Spiel will jedes Gerät einzeln
    apart: bool,
    pub heard: Option<String>,
}
fn mouse_name(b: MouseButton) -> Option<String> {
    let known = matches!(b, MouseButton::Other(_));
    (!known).then(|| format!("Mouse{b:?}"))
}
impl Keys {
    pub fn key(&mut self, k: KeyCode, down: bool) {
        self.press(format!("{k:?}"), down);
    }
    pub fn button(&mut self, b: MouseButton, down: bool) {
        if let Some(n) = mouse_name(b) {
            self.press(n, down);
        }
    }
    fn press(&mut self, n: String, down: bool) {
        if !down {
            self.held.remove(&n);
            return;
        }
        self.pad = false;
        // Escape bricht das Warten auf eine Taste ab, auch wenn ein Knopf gemeint war
        if self.listen.is_some() && (self.listen == Some(Device::Keys) || n == "Escape") {
            self.listen = None;
            self.heard = Some(if n == "Escape" { String::new() } else { n });
            return;
        }
        self.taps.insert(n.clone());
        self.held.insert(n);
    }
    pub fn moved(&mut self, x: f64, y: f64) {
        self.mouse += Vec2::new(x as f32, y as f32);
    }
    pub fn scrolled(&mut self, k: f32) {
        self.wheel += k;
        let n = if k > 0.0 { "WheelUp" } else { "WheelDown" };
        self.press(n.into(), true);
        self.held.remove(n);
    }
    pub fn pointed(&mut self, at: Vec2) {
        // Ein Zittern der Maus beendet das Spielen mit dem Controller nicht
        self.pad &= self.at.distance(at) < 3.0;
        self.at = at;
    }
    pub fn clear(&mut self) {
        (self.held, self.taps) = Default::default();
        (self.mouse, self.wheel, self.latched) = (Vec2::ZERO, 0.0, 0);
    }
    pub fn playstation(&self) -> bool {
        self.pads.playstation
    }
    /// Vibration und das Warten auf eine Taste, wie das Skript es will
    pub fn serve(&mut self, d: &mut Desk) {
        let k = d.settings.get("controls.vibration").num() / 100.0;
        self.apart = d.apart;
        if self.apart {
            d.pads = self.pads.names();
        }
        d.rumble.drain(..).filter(|r| self.pad || r.pad.is_some()).for_each(|r| self.pads.rumble(&r, k));
        if self.listen != d.listen {
            self.listen = d.listen;
            self.pads.seen.clear();
        }
    }
    /// Eingabe für ein Bild abholen. `cursor`: der Zeiger ist zu sehen und die Maus dreht nicht
    pub fn take(&mut self, dt: f32, s: &Settings, cursor: bool) -> Input {
        self.map.follow(s);
        self.pads.poll();
        if self.pads.used {
            self.pad = true;
        }
        if self.listen == Some(Device::Pad)
            && let Some(b) = self.pads.seen.pop()
        {
            (self.listen, self.heard) = (None, Some(b));
            self.pads.held.clear();
        }
        let mut i = Input { dt, wheel: std::mem::take(&mut self.wheel), ..Default::default() };
        let taps = std::mem::take(&mut self.taps);
        let [left, right] = s.sticks();
        i.seats = self.apart.then(|| self.seats(&taps, s, dt));
        for b in &self.map.binds {
            let on = match b.device {
                Device::Keys => (self.held.contains(&b.key) || taps.contains(&b.key)) as u32 as f32,
                Device::Pad => self.pads.value(&b.key),
            };
            if on > 0.5 {
                i.down |= b.bit;
            }
            if let Some(p) = b.pull {
                i.pull[p] = i.pull[p].max(on);
            }
        }
        // Gehen mit den Tasten, und mit dem Steuerkreuz, wo es frei ist
        let keys = |bit: Bits| {
            let mut l = self.map.binds.iter().filter(|b| b.bit == bit);
            l.any(|b| match b.device {
                Device::Keys => self.held.contains(&b.key),
                Device::Pad => self.map.cross && self.pads.held.contains(&b.key),
            }) as i32 as f32
        };
        let [l, r, f, b] = self.map.walk.map(keys);
        i.mv = Vec2::new(r - l, f - b).clamp_length_max(1.0);
        i.look = std::mem::take(&mut self.mouse) * self.map.mouse;
        let (mut walk, mut look) = self.pads.sticks();
        if s.get("controls.swap_sticks").on() {
            (walk, look) = (look, walk);
        }
        let (walk, look) = (left.apply(walk), right.apply(look));
        if walk != Vec2::ZERO {
            i.mv = walk;
        }
        self.pad |= walk != Vec2::ZERO || look != Vec2::ZERO;
        i.look += right.curve(look) * s.look_speed().1 * Vec2::new(1.0, -1.0) * dt;
        i.at = (cursor && !self.pad).then_some(self.at);
        i.pad = self.pad;
        if i.seats.is_some() {
            self.second(&taps, s, &mut i);
        }
        self.latch(&mut i);
        i
    }
    /// Umschalten statt halten
    fn latch(&mut self, i: &mut Input) {
        let t = self.map.toggles;
        self.latched = (self.latched ^ i.down & !self.before) & t;
        self.before = i.down;
        if i.mv.length() < 0.1 {
            self.latched &= !self.map.sprint;
        }
        i.down = i.down & !t | self.latched;
    }
}
impl Map {
    fn follow(&mut self, s: &Settings) {
        if self.from.as_ref() == Some(&s.saved) {
            return;
        }
        self.from = Some(s.saved.clone());
        self.binds.clear();
        self.toggles = 0;
        for (k, a) in s.actions.list.iter().enumerate() {
            for device in Device::ALL {
                let one = |key: &String| Bind { device, key: key.clone(), bit: 1 << k, pull: s.actions.pull(&a.name) };
                self.binds.extend(s.bound(a, device).iter().map(one));
            }
            if a.hold && s.get(&format!("controls.hold_{}", a.name)).text() == "toggle" {
                self.toggles |= 1 << k;
            }
        }
        let bit = |n: &str| s.actions.bit(n).unwrap_or(0);
        self.walk = ["left", "right", "up", "down"].map(bit);
        let walk = self.walk.iter().fold(0, |a, b| a | b);
        let fixed = |b: &Bind| s.actions.list.iter().enumerate().any(|(k, a)| a.fixed && b.bit == (1 as Bits) << k);
        let pads = self.binds.iter().filter(|b| b.device == Device::Pad);
        let (walks, others): (Vec<&Bind>, Vec<&Bind>) = pads.partition(|b| b.bit & walk != 0);
        let cross = walks.iter().all(|w| others.iter().all(|b| b.key != w.key || fixed(b)));
        self.cross = cross;
        self.sprint = bit("sprint");
        self.mouse = s.look_speed().0;
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    fn press(k: &mut Keys, s: &Settings, n: &str, down: bool) -> Input {
        k.press(n.into(), down);
        k.take(0.016, s, false)
    }
    #[test]
    fn old_keys_do_what_they_did() {
        let (mut k, s) = (Keys::default(), Settings::builtin());
        let i = press(&mut k, &s, "Space", true);
        let old = Input::action("dodge").unwrap() | Input::action("skip").unwrap();
        assert_eq!(i.down & 0xffff, old);
        press(&mut k, &s, "Space", false);
        let i = press(&mut k, &s, "KeyW", true);
        assert_eq!((i.mv, i.down & 0xffff), (Vec2::Y, Input::action("up").unwrap()));
    }
    #[test]
    fn a_free_cross_walks() {
        let (mut k, mut s) = (Keys::default(), Settings::builtin());
        k.pads.held.insert("DPadLeft".into());
        k.map.follow(&s);
        assert!(k.map.cross);
        s.bind("heal", Device::Pad, 0, "DPadUp").unwrap();
        k.map.follow(&s);
        assert!(!k.map.cross);
    }
    #[test]
    fn a_short_tap_is_not_lost() {
        let (mut k, s) = (Keys::default(), Settings::builtin());
        k.press("KeyJ".into(), true);
        k.press("KeyJ".into(), false);
        assert_eq!(k.take(0.016, &s, false).down & 1, 1);
        assert_eq!(k.take(0.016, &s, false).down & 1, 0);
    }
    #[test]
    fn toggled_block_stays_and_leaves() {
        let (mut k, mut s) = (Keys::default(), Settings::builtin());
        s.set("controls.hold_block", "toggle".into()).unwrap();
        let block = Input::action("block").unwrap();
        for want in [true, false] {
            assert_eq!(press(&mut k, &s, "KeyF", true).down & block != 0, want);
            assert_eq!(k.take(0.016, &s, false).down & block != 0, want);
            assert_eq!(press(&mut k, &s, "KeyF", false).down & block != 0, want);
        }
    }
    #[test]
    fn waiting_for_a_key_swallows_it() {
        let (mut k, s) = (Keys::default(), Settings::builtin());
        k.listen = Some(Device::Keys);
        assert_eq!(press(&mut k, &s, "KeyJ", true).down, 0);
        assert_eq!(k.heard.take().as_deref(), Some("KeyJ"));
        k.listen = Some(Device::Pad);
        press(&mut k, &s, "Escape", true);
        assert_eq!(k.heard.take().as_deref(), Some(""));
    }
}
