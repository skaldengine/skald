//! Stellungen des Mischpults: `[snapshot]` aus Skripten, Zeitlupe, unter Wasser und die Regler des Spielers.
use super::{Audio, book::Book};
use crate::world::World;
use skald_sound::{
    gain,
    mixer::{BusSet, Msg},
};
use std::collections::BTreeMap;

struct Active {
    now: f32,
    goal: f32,
    /// Änderung je Sekunde
    rate: f32,
}
#[derive(Default)]
pub(super) struct Blend {
    on: BTreeMap<String, Active>,
    /// Regler des Spielers je Bus
    own: BTreeMap<&'static str, f32>,
    sent: Vec<BusSet>,
}
impl Blend {
    pub fn renew(&mut self, b: &Book) {
        self.on.retain(|n, _| b.desk.snapshots.contains_key(n));
        self.sent = vec![];
    }
    pub fn own(&mut self, bus: &'static str, v: f32) {
        self.own.insert(bus, v.max(0.0));
    }
    pub fn want(&mut self, b: &Book, name: &str, weight: f32, fade: Option<f32>) {
        let Some((usual, _)) = b.desk.snapshots.get(name) else {
            let have: Vec<_> = b.desk.snapshots.keys().map(|s| s.as_str()).collect();
            log::warn!("There is no snapshot '{name}' in sound.toml. Available: {}", have.join(", "));
            return;
        };
        let goal = weight.clamp(0.0, 1.0);
        let a = self.on.entry(name.into()).or_insert(Active { now: 0.0, goal: 0.0, rate: 0.0 });
        if (a.goal - goal).abs() > 1e-4 {
            (a.goal, a.rate) = (goal, (goal - a.now).abs() / fade.unwrap_or(*usual).max(0.01));
        }
    }
    /// Alle Stellungen zurück, jede in ihrer üblichen Zeit
    pub fn rest(&mut self, b: &Book) {
        for (n, a) in &mut self.on {
            let usual = b.desk.snapshots.get(n).map_or(1.0, |s| s.0);
            (a.goal, a.rate) = (0.0, a.now / usual.max(0.01));
        }
    }
    /// Alle aktiven Stellungen übereinander, je Bus
    fn mix(&self, b: &Book, bus: usize) -> BusSet {
        let (mut db, mut cutoff) = (0.0, 20000.0f32);
        for (n, a) in self.on.iter().filter(|a| a.1.now > 0.0) {
            for (_, s) in b.desk.snapshots[n].1.iter().filter(|s| s.0 == bus) {
                db += s.volume * a.now;
                // Tonhöhen wandern im Verhältnis
                cutoff = cutoff.min(20000.0 * (s.cutoff / 20000.0).powf(a.now));
            }
        }
        BusSet { gain: gain(db) * self.own.get(&*b.desk.buses[bus].name).copied().unwrap_or(1.0), cutoff }
    }
    pub fn state(&self) -> BTreeMap<&str, f32> {
        self.on.iter().filter(|a| a.1.now > 0.0).map(|(n, a)| (n.as_str(), a.now)).collect()
    }
}
impl Audio {
    pub(super) fn run_blend(&mut self, w: &World, dt: f32) {
        let deep = self.values.get("depth").copied().unwrap_or(0.0);
        let (slow, wet) = (w.time_scale < 0.6 && w.time_scale > 0.0, deep > 0.0);
        self.blend.want(&self.book, "slow", slow as u8 as f32, None);
        self.blend.want(&self.book, "water", wet as u8 as f32, None);
        for a in self.blend.on.values_mut() {
            let step = a.rate * dt;
            a.now += (a.goal - a.now).clamp(-step, step);
        }
        let n = self.book.desk.buses.len();
        self.blend.sent.resize(n, BusSet::default());
        for k in 0..n {
            let s = self.blend.mix(&self.book, k);
            if s != self.blend.sent[k] {
                self.blend.sent[k] = s;
                self.board.send(Msg::Bus(k, s));
            }
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn snapshots_add_up_and_blend_in() {
        let b = Book::default();
        let mut x = Blend::default();
        x.want(&b, "slow", 1.0, None);
        x.want(&b, "water", 1.0, None);
        let fx = b.desk.bus("effects").unwrap();
        x.on.get_mut("slow").unwrap().now = 1.0;
        assert!((x.mix(&b, fx).cutoff - 700.0).abs() < 1.0);
        x.on.get_mut("water").unwrap().now = 1.0;
        let m = x.mix(&b, fx);
        assert!((m.cutoff - 420.0).abs() < 1.0 && (m.gain - gain(-4.0)).abs() < 1e-3);
        assert_eq!(x.mix(&b, b.desk.bus("music").unwrap()), BusSet::default());
        x.own("effects", 0.5);
        assert!((x.mix(&b, fx).gain - gain(-4.0) * 0.5).abs() < 1e-3);
    }
}
