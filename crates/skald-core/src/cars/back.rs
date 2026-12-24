//! Zurück auf die Straße: auf Wunsch des Spielers, oder weil ein Fahrer von allein nicht mehr weiterkommt.
use super::{Driver, Garage, Vehicle};
use crate::world::World;
use glam::{Vec2, Vec3};
use skald_drive::{
    pilot::{Mood, Pilot},
    track::Road,
};

/// Näher beieinander ist es dieselbe Stelle, m
const SAME: f32 = 40.0;
/// So viel weiter vorn kommt er bei jedem weiteren Mal zurück, m
const PAST: f32 = 12.0;

/// Zurück auf die Straße, dort wo es sie verlassen hat, ohne Tempo
pub fn put_back(v: &mut Vehicle, r: &Road) {
    put_ahead(v, r, 0.0);
}
/// Dasselbe `by` Meter weiter vorn, höchstens 50: So weit zählt es noch als gefahren, und kein Ziel wird übersprungen
pub(super) fn put_ahead(v: &mut Vehicle, r: &Road, by: f32) {
    let at = r.place(v.car.origin()).or_else(|| v.lap.seen(r)).unwrap_or_default();
    let s = r.wrap(at.s + by);
    let room = (r.at(s).half - v.make.desc.size[1] * 0.5 - 0.3).max(0.0);
    let (pos, rot) = r.pose(s, at.t.clamp(-room, room));
    v.car.place(pos + rot * Vec3::Y * 0.05, rot, 0.0);
    if by <= 0.0 {
        v.lap.moved();
    }
    v.ghost = 2.5;
}
impl Garage {
    /// Wer zurückgesetzt wurde, könnte mitten in einem anderen Auto stehen: Eine Weile fährt er durch alle hindurch, und
    /// erst wenn er frei steht, stoßen sie wieder aneinander
    pub(super) fn ghosts(&mut self, w: &mut World) {
        if self.cars.values().all(|v| v.ghost <= 0.0 && !v.through) {
            return;
        }
        let place = |v: &Vehicle| {
            let [l, wide, _] = v.make.desc.size;
            (v.car.s.pos.as_vec3(), Vec2::new(wide, l) * 0.5)
        };
        let all: Vec<_> = self.cars.iter().map(|(id, v)| (*id, place(v))).collect();
        for (id, v) in &mut self.cars {
            v.ghost = (v.ghost - w.dt).max(0.0);
            // Ein vorausgesehenes stößt hier ohnehin niemanden an
            if v.ahead.as_ref().is_some_and(|a| a.guess) {
                v.through = false;
                continue;
            }
            let ((at, half), back) = (place(v), v.car.s.rot.inverse());
            let within = |o: &(u32, (Vec3, Vec2))| {
                let (d, room) = ((back * (o.1.0 - at)).abs(), half + o.1.1);
                o.0 != *id && d.y < 1.5 && d.x < room.x && d.z < room.y
            };
            if v.through && v.ghost <= 0.0 && all.iter().any(within) {
                v.ghost = 0.1;
            }
            if v.through != (v.ghost > 0.0) {
                v.through = !v.through;
                w.phys.car_through(*id, v.through);
            }
        }
    }
}
impl Driver {
    pub fn new(mood: Mood, seed: u64) -> Self {
        Self { pilot: Pilot::new(mood, seed), pace: Default::default(), basis: [-1.0, 0.0, 0.0, 0.0], back: (0.0, 0) }
    }
    /// Das Auto ist ein anderes geworden: Alles neu rechnen
    pub(super) fn forget(&mut self) {
        self.basis = [f32::INFINITY; 4];
    }
    /// Ein neues Rennen
    pub fn afresh(&mut self) {
        self.pilot.afresh();
        self.back = (0.0, 0);
    }
    /// Er muss bei `s` zurück auf die Straße. Steckt er immer wieder an derselben Stelle, steht dort etwas im Weg, und
    /// er kommt dahinter zurück: so viele Meter weiter
    pub(super) fn again(&mut self, r: &Road, s: f32) -> f32 {
        let (last, times) = self.back;
        let times = if times > 0 && r.gap(last, s).abs() < SAME { times + 1 } else { 1 };
        self.back = (s, times);
        PAST * (times.min(5) - 1) as f32
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use skald_drive::{Surfaces, track::TrackDesc};

    #[test]
    fn whoever_is_stuck_at_one_place_comes_back_behind_it() {
        let text = "points = \"\"\"\n0 0\n0 -300\n200 -300\n200 0\n\"\"\"";
        let r = Road::new(&TrackDesc::parse(text).unwrap(), &Surfaces::default(), &|_, _| 0.0).unwrap();
        let mut d = Driver::new(Mood::default(), 1);
        let far: Vec<f32> = [100.0, 101.0, 113.0, 137.0, 300.0].map(|s| d.again(&r, s)).to_vec();
        assert_eq!(far, [0.0, 12.0, 24.0, 36.0, 0.0]);
    }
}
