//! Was Skripte an Gewässern ändern: Stand und Stärke der Dünung. Seen und Flüsse einer Landschaft liegen in der Welt nur
//! um die Kamera, ihr Stand gilt aber überall und bleibt, auch wenn gerade niemand hinsieht.
use super::{Pool, Pools, Surface};
use glam::Vec2;
use serde::{Deserialize, Serialize};
use skald_render::{SeaKept, WaterDesc};

/// Stand eines Gewässers, sein Ziel und wie schnell er dorthin steigt, dasselbe für die Dünung
#[derive(Clone, Copy, Debug, PartialEq, Serialize, Deserialize)]
pub(super) struct Stand {
    lift: f32,
    goal: f32,
    pace: f32,
    rouse: (f32, f32),
    gain: f32,
}
impl Stand {
    /// Wie die Szene es hingestellt hat
    pub fn is_first(&self) -> bool {
        self.lift == 0.0 && self.goal == 0.0 && self.rouse.0 == 1.0 && self.gain == 1.0
    }
}
/// Alle Stände, zum Zurückspulen
pub struct Kept {
    all: Vec<Stand>,
    clock: f32,
    sea: Option<SeaKept>,
}
impl Pool {
    pub(super) fn stand(&self) -> Stand {
        let gain = self.swell.as_ref().map_or(1.0, |s| s.gain);
        Stand { lift: self.lift, goal: self.goal, pace: self.pace, rouse: self.rouse, gain }
    }
    pub(super) fn put(&mut self, s: &Stand) {
        (self.lift, self.goal, self.pace, self.rouse) = (s.lift, s.goal, s.pace, s.rouse);
        if let Some(w) = &mut self.swell {
            w.gain = s.gain;
        }
    }
    /// Soll sein Stand Zelle für Zelle gerechnet werden?
    pub fn is_computed(&self) -> bool {
        self.desc.sim.is_some()
    }
    /// Seinen Stand übernehmen
    pub(super) fn resume(&mut self, o: &Self) {
        self.put(&o.stand());
    }
    /// Dasselbe Gewässer einer Landschaft, nur um eine andere Kamera gelegt
    pub(super) fn follows(&self, d: &WaterDesc) -> bool {
        d.land && self.desc.land && !d.name.is_empty() && self.desc.name == d.name
    }
    /// Ein Bild näher an das, was ein Skript wollte
    fn rise(&mut self, dt: f32) {
        self.lift += (self.goal - self.lift).clamp(-self.pace * dt, self.pace * dt);
        if let Some(s) = &mut self.swell {
            s.gain += (self.rouse.0 - s.gain).clamp(-self.rouse.1 * dt, self.rouse.1 * dt);
        }
    }
    fn at_time(&mut self, t: f32) {
        if let Some(s) = &mut self.swell {
            s.at_time(t);
        }
    }
}
impl Pools {
    /// Alle Gewässer einer Landschaft, in ihrer Reihenfolge. Was es schon gab, behält seinen Stand
    pub fn settle<'a>(&mut self, all: impl Iterator<Item = &'a WaterDesc>) {
        let old = std::mem::take(&mut self.land);
        for d in all {
            let mut new = Pool::still(d);
            if let Some(o) = old.iter().find(|o| o.follows(d)) {
                new.resume(o);
            }
            self.land.push(new);
        }
        let land = &self.land;
        self.list.iter_mut().for_each(|p| p.copy = land.iter().any(|o| o.follows(&p.desc)));
        self.find_sea();
        self.tell();
    }
    /// Jedes Gewässer einmal, wo immer die Kamera ist
    pub(super) fn own(&self) -> impl Iterator<Item = &Pool> {
        self.land.iter().chain(self.list.iter().filter(|p| !p.copy))
    }
    pub(super) fn own_mut(&mut self) -> impl Iterator<Item = &mut Pool> {
        self.land.iter_mut().chain(self.list.iter_mut().filter(|p| !p.copy))
    }
    pub fn find(&mut self, name: &str) -> Option<&mut Pool> {
        // Das der Szene zuerst, falls eines der Landschaft genauso heißt
        match self.list.iter().position(|p| !p.desc.land && p.desc.name == name) {
            Some(k) => Some(&mut self.list[k]),
            None => self.own_mut().find(|p| p.desc.name == name),
        }
    }
    pub fn names(&self) -> Vec<&str> {
        self.own().map(|p| p.name()).filter(|n| !n.is_empty()).collect()
    }
    /// Name des Gewässers `k` der Landschaft
    pub fn land_name(&self, k: usize) -> &str {
        self.land.get(k).map_or("", |p| p.name())
    }
    /// Bewegt sich hier irgendein Wasser von selbst? Für alle Mitspieler dieselbe Antwort
    pub fn moving(&self) -> bool {
        self.own().any(|p| p.moves() || p.desc.land && p.is_computed())
    }
    /// Gewässer `k` der Landschaft an dieser Stelle, wenn sie sein ruhiges Wasser als `w` kennt. Gerechnetes ist hier
    /// flach: Das gibt es nur um die Kamera
    pub fn over(&self, k: usize, p: Vec2, w: Surface) -> Surface {
        match self.land.get(k) {
            Some(q) if (q.swell.is_some() || q.is_sea()) && q.desc.path.is_empty() && !q.is_computed() => {
                q.plain(p, self.sea.as_deref(), self.ground.as_deref())
            }
            Some(q) => Surface { y: w.y + q.lift, ..w },
            None => w,
        }
    }
    /// Ein Bild weiter
    pub(super) fn rise(&mut self, dt: f32, time: f32) {
        self.own_mut().for_each(|p| p.rise(dt));
        let air = self.air.unwrap_or_default();
        self.sea.iter_mut().for_each(|o| o.sea.blow(air, dt));
        self.clock = time;
        self.tell();
    }
    /// Was um die Kamera liegt, steht so wie dasselbe Gewässer in der Landschaft
    pub(super) fn tell(&mut self) {
        let time = self.clock;
        self.sea.iter_mut().for_each(|o| o.sea.at_time(time));
        self.land.iter_mut().for_each(|p| p.at_time(time));
        for p in &mut self.list {
            if p.copy
                && let Some(o) = self.land.iter().find(|o| o.follows(&p.desc))
            {
                p.resume(o);
            }
            p.at_time(time);
        }
    }
    pub fn keep(&self) -> Kept {
        let sea = self.sea.as_ref().map(|o| o.sea.keep());
        Kept { all: self.own().map(Pool::stand).collect(), clock: self.clock, sea }
    }
    pub fn go_back(&mut self, k: &Kept) {
        self.own_mut().zip(&k.all).for_each(|(p, s)| p.put(s));
        self.clock = k.clock;
        if let (Some(o), Some(k)) = (&mut self.sea, &k.sea) {
            o.sea.go_back(k);
        }
        self.tell();
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use glam::Vec3;
    use skald_render::{SwellDesc, WaterSet};
    use std::sync::Arc;

    fn lake(name: &str, size: f32) -> WaterDesc {
        let swell = Some(SwellDesc { height: 1.0, ..Default::default() });
        WaterDesc { name: name.into(), size: [size; 2], swell, land: true, ..Default::default() }
    }
    #[test]
    fn a_lake_keeps_its_level_while_the_camera_is_elsewhere() {
        let mut p = Pools::default();
        let all = [lake("near", 90.0), lake("far", 80.0)];
        p.settle(all.iter());
        p.follow(&Arc::new(WaterSet::new(&all[..1])));
        assert_eq!(p.names(), ["near", "far"]);
        p.find("near").unwrap().tide(3.0, 0.0);
        p.find("far").unwrap().tide(2.0, 1.0);
        p.rise(0.5, 7.0);
        assert_eq!((p.list[0].lift, p.land[1].lift), (3.0, 1.0));
        p.follow(&Arc::new(WaterSet::new(&all[1..])));
        assert_eq!((p.list[0].name(), p.list[0].lift), ("far", 1.0));
        p.follow(&Arc::new(WaterSet::new(&all[..1])));
        assert_eq!(p.list[0].lift, 3.0, "it was out of sight for a while");
    }
    #[test]
    fn far_water_has_the_same_waves_and_goes_back() {
        let mut p = Pools::default();
        let all = [lake("tarn", 90.0)];
        p.settle(all.iter());
        let set = Arc::new(WaterSet::new(&all));
        p.follow(&set);
        p.rise(0.1, 3.0);
        let at = Vec2::new(5.0, 9.0);
        let flat = Surface { y: 0.0, depth: f32::MAX, flow: Vec3::ZERO, normal: Vec3::Y };
        let y = |p: &Pools| (p.over(0, at, flat).y, p.at(&set, Vec3::new(at.x, 0.0, at.y)).unwrap().1.y);
        let before = y(&p);
        assert!(before.0 == before.1 && before.0 != 0.0, "{before:?}");
        let kept = p.keep();
        p.find("tarn").unwrap().tide(2.0, 1.0);
        p.rise(0.5, 3.5);
        assert_eq!(p.land[0].lift, 1.0);
        p.go_back(&kept);
        assert_eq!((p.land[0].lift, y(&p)), (0.0, before));
    }
}
