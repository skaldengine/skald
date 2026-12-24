//! Kurz vor einem Stoß wird ein geführtes Auto frei: Dann rechnet es die Physik wie jedes andere, mit seinem Tempo und
//! getretener Bremse. Ist nichts geschehen, fährt es gleich weiter. Sonst steht es erst eine Weile da, und wenn es noch
//! fahren kann, gleitet es zurück auf seine Spur. Ein Wrack bleibt liegen, bis alle weit weg sind.
use super::{How, Seen, Streets, watch::far};
use crate::world::World;
use glam::{Quat, Vec3};
use skald_drive::{
    Pedals,
    street::{Kind, Thing},
};

/// So nah muss etwas kommen, m, und so viele Sekunden vorher zählt es schon
const CLOSE: (f32, f32) = (0.15, 0.06);
/// So lange erholt sich der Fahrer von einem Stoß, s
const SHOCK: f32 = 4.0;
/// So schwer beschädigt fährt keins mehr
const WRECK: f32 = 0.35;
/// Weiter weg räumt jemand ein Wrack fort, m
const TIDY: f32 = 250.0;

/// Trifft ein Auto dort im nächsten Augenblick dieses Ding?
fn touches(pos: Vec3, dir: Vec3, vel: Vec3, k: Kind, t: &Thing) -> bool {
    let d = t.pos - pos;
    if d.y.abs() > 2.5 || d.length_squared() > (k.long + t.long + 8.0).powi(2) {
        return false;
    }
    let side = Vec3::new(-dir.z, 0.0, dir.x);
    let (deep, wide) = (t.dir.dot(dir).abs(), t.dir.dot(side).abs());
    let rush = t.vel - vel;
    let gap = |axis: Vec3, own: f32, other: f32| {
        let at = d.dot(axis);
        // Nur was näher kommt, zählt schon vorher
        let closing = (-rush.dot(axis) * at.signum()).max(0.0);
        at.abs() - own - other - CLOSE.0 - closing * CLOSE.1
    };
    gap(dir, k.long, deep * t.long + wide * t.half) < 0.0 && gap(side, k.half, wide * t.long + deep * t.half) < 0.0
}
impl Streets {
    pub(super) fn release(&mut self, w: &mut World, things: &[Thing]) {
        if things.is_empty() {
            return;
        }
        for i in 0..self.seen.len() {
            let a = &self.flow.agents[i];
            if self.seen[i].how != How::Near || a.loose {
                continue;
            }
            let ((pos, dir), k) = (a.spot(&self.flow.net, 0.0), self.flow.kinds[a.kind as usize]);
            let vel = dir * a.v;
            if !things.iter().any(|t| t.who != i as u32 && touches(pos, dir, vel, k, t)) {
                continue;
            }
            let s = &mut self.seen[i];
            let Some(v) = w.car_mut(s.thing) else { continue };
            (v.led, v.car.s.vel) = (false, vel);
            *s = Seen { how: How::Near, thing: s.thing, ..Default::default() };
            self.flow.agents[i].loose = true;
        }
    }
    pub(super) fn settle(&mut self, w: &mut World, eyes: &[Vec3], things: &[Thing]) {
        for i in 0..self.seen.len() {
            if !self.flow.agents[i].loose {
                continue;
            }
            let s = &mut self.seen[i];
            if s.how != How::Near {
                // Es wartet auf einen Platz
                s.still += w.dt;
                if s.still > 1.0 {
                    self.elsewhere(i, eyes);
                }
                continue;
            }
            let Some(v) = w.car_mut(s.thing) else {
                self.elsewhere(i, eyes);
                continue;
            };
            let speed = v.car.s.vel.length();
            // Im Stand gebremst legte die Automatik den Rückwärtsgang ein
            let (brake, hand) = if speed > 0.8 { (0.9, 0.0) } else { (0.0, 1.0) };
            v.car.pedals = Pedals { brake, hand, ..Default::default() };
            let (pos, rot) = (v.car.origin(), v.car.s.rot);
            let fit = v.damage < WRECK && !v.car.s.down && (rot * Vec3::Y).y > 0.85;
            s.hit |= v.bang > 0.03;
            let dt = w.dt;
            s.loose += dt;
            s.still = if speed < 0.5 { s.still + dt } else { 0.0 };
            if s.loose > 5.0 && far(eyes, pos) > self.desc.far.min(TIDY) {
                w.remove(s.thing);
                self.elsewhere(i, eyes);
                continue;
            }
            let calm = if s.hit { s.still > SHOCK + (i % 4) as f32 } else { s.loose > 0.5 };
            if !calm {
                continue;
            }
            if fit && self.back(w, i, (pos, rot), speed, things) {
                continue;
            }
            let s = &mut self.seen[i];
            // Später noch einmal
            s.still = 0.0;
            if !s.hit {
                s.loose = 0.0;
            }
        }
    }
    /// Zurück auf die Spur, wenn dort niemand im Weg ist
    fn back(&mut self, w: &mut World, i: usize, at: (Vec3, Quat), speed: f32, things: &[Thing]) -> bool {
        let dir = at.1 * Vec3::NEG_Z;
        let k = self.flow.kinds[self.flow.agents[i].kind as usize];
        if things.iter().any(|t| t.who != i as u32 && touches(at.0, dir, dir * speed, k, t))
            || !self.flow.rejoin(i, at.0, dir)
        {
            return false;
        }
        self.flow.agents[i].v = speed;
        let (pos, rot) = self.pose(w, i, true);
        let s = &mut self.seen[i];
        *s = Seen { how: How::Near, thing: s.thing, ..Default::default() };
        s.slide = Some((at.0 - pos, (rot.inverse() * at.1).normalize()));
        if let Some(v) = w.car_mut(s.thing) {
            (v.led, v.car.pedals) = (true, Pedals::default());
        }
        true
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use skald_drive::street::NONE;

    fn thing(x: f32, z: f32, vel: Vec3) -> Thing {
        Thing { who: NONE, pos: Vec3::new(x, 0.0, z), vel, dir: Vec3::NEG_Z, long: 2.2, half: 0.9 }
    }
    #[test]
    fn only_what_is_about_to_hit_it_counts() {
        let k = Kind { long: 2.2, half: 0.9, pull: 2.0 };
        let hits = |t: Thing| touches(Vec3::ZERO, Vec3::NEG_Z, Vec3::NEG_Z * 10.0, k, &t);
        let same = Vec3::NEG_Z * 10.0;
        // Zwei Meter dahinter und ebenso schnell, und in der Spur daneben mit dem dreifachen Tempo
        assert!(!hits(thing(0.0, 6.4, same)));
        assert!(!hits(thing(3.2, 1.0, same * 3.0)));
        // Von hinten mit 20 m/s mehr
        assert!(hits(thing(0.3, 5.4, same * 3.0)));
        // Dasselbe, aber es fährt weg
        assert!(!hits(thing(0.3, -5.4, same * 3.0)));
        // Schon daneben, und es zieht herüber
        assert!(hits(thing(2.2, 0.0, same + Vec3::NEG_X * 6.0)));
    }
}
