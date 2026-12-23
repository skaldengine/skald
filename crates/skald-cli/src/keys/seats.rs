//! Dieselben Eingaben noch einmal je Gerät: Tastatur, ihre zweite Hälfte und bis zu vier Controller.
use super::Keys;
use glam::Vec2;
use skald_core::{
    input::{Bits, Device, Input, SEATS, Seat},
    settings::Settings,
};
use std::{collections::HashSet, sync::Arc};

impl Keys {
    fn on(&self, taps: &HashSet<String>, key: &str) -> bool {
        self.held.contains(key) || taps.contains(key)
    }
    /// Alle Plätze. Dass eine Taste einrastet, gibt es hier nicht: Das wäre für jeden Spieler etwas anderes
    pub(super) fn seats(&self, taps: &HashSet<String>, s: &Settings, dt: f32) -> Arc<[Seat; SEATS.len()]> {
        let mut all = [Seat::default(); SEATS.len()];
        let second: HashSet<&str> = s.actions.list.iter().flat_map(|a| &a.keys2).map(|k| &k[..]).collect();
        let first = &mut all[0];
        first.here = true;
        for b in self.map.binds.iter().filter(|b| b.device == Device::Keys && !second.contains(&b.key[..])) {
            first.press(b.bit, b.pull, self.on(taps, &b.key) as u32 as f32);
        }
        // Gehen heißt halten: ein kurzer Drücker zählt nicht als Schritt
        let held = |bit: Bits| {
            let mut l = self.map.binds.iter().filter(|b| b.device == Device::Keys && !second.contains(&b.key[..]));
            l.any(|b| b.bit == bit && self.held.contains(&b.key))
        };
        first.mv = way(self.map.walk.map(held));
        first.look = self.mouse * self.map.mouse;
        all[1].here = !second.is_empty();
        self.half(taps, s, &mut all[1]);
        let [left, right] = s.sticks();
        for (k, seat) in all[2..].iter_mut().enumerate() {
            let Some((value, [mut walk, mut look])) = self.pads.one(k) else { continue };
            seat.here = true;
            for b in self.map.binds.iter().filter(|b| b.device == Device::Pad) {
                seat.press(b.bit, b.pull, value(&b.key));
            }
            if s.get("controls.swap_sticks").on() {
                (walk, look) = (look, walk);
            }
            seat.mv = left.apply(walk);
            if seat.mv == Vec2::ZERO && self.map.cross {
                let on = |bit: Bits| {
                    let mut l = self.map.binds.iter().filter(|b| b.device == Device::Pad && b.bit == bit);
                    l.any(|b| value(&b.key) > 0.5)
                };
                seat.mv = way(self.map.walk.map(on));
            }
            seat.look = right.curve(right.apply(look)) * s.look_speed().1 * Vec2::new(1.0, -1.0) * dt;
        }
        Arc::new(all)
    }
    /// Die Tasten aus `keys2`
    fn half(&self, taps: &HashSet<String>, s: &Settings, seat: &mut Seat) {
        for (k, a) in s.actions.list.iter().enumerate() {
            for key in &a.keys2 {
                seat.press(1 << k, s.actions.pull(&a.name), self.on(taps, key) as u32 as f32);
            }
        }
        let held = |n: &str| s.actions.get(n).is_some_and(|a| a.keys2.iter().any(|k| self.held.contains(k)));
        seat.mv = way(["left", "right", "up", "down"].map(held));
    }
    /// Für alle zusammen zählt auch die zweite Hälfte der Tastatur
    pub(super) fn second(&self, taps: &HashSet<String>, s: &Settings, i: &mut Input) {
        let mut seat = Seat::default();
        self.half(taps, s, &mut seat);
        i.down |= seat.down;
        if i.mv == Vec2::ZERO {
            i.mv = seat.mv;
        }
        i.pull.iter_mut().zip(seat.pull).for_each(|(a, b)| *a = a.max(b));
    }
}
trait Press {
    fn press(&mut self, bit: Bits, pull: Option<usize>, on: f32);
}
impl Press for Seat {
    fn press(&mut self, bit: Bits, pull: Option<usize>, on: f32) {
        if on > 0.5 {
            self.down |= bit;
        }
        if let Some(p) = pull {
            self.pull[p] = self.pull[p].max(on);
        }
    }
}
fn way([l, r, f, b]: [bool; 4]) -> Vec2 {
    let n = |on: bool| on as i32 as f32;
    Vec2::new(n(r) - n(l), n(f) - n(b)).clamp_length_max(1.0)
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn two_people_share_a_keyboard() {
        let (mut k, mut s) = (Keys { apart: true, ..Default::default() }, Settings::builtin());
        let mut acts = (*s.actions).clone();
        let up = acts.index("up").unwrap();
        acts.list[up].keys2 = vec!["ArrowUp".into()];
        s.actions = Arc::new(acts);
        k.press("KeyW".into(), true);
        k.press("ArrowUp".into(), true);
        let i = k.take(0.016, &s, false);
        let seats = i.seats.unwrap();
        assert_eq!((seats[0].mv, seats[1].mv, seats[2].here), (Vec2::Y, Vec2::Y, false));
        k.press("KeyW".into(), false);
        let i = k.take(0.016, &s, false);
        let seats = i.seats.unwrap();
        assert_eq!((seats[0].mv, seats[1].mv, i.mv), (Vec2::ZERO, Vec2::Y, Vec2::Y));
    }
}
