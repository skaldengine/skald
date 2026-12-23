//! Wer sonst noch auf dem Weg ist: andere Autos und die Leute, auf die er achtet. Für den Fahrer sind beide dasselbe,
//! etwas mit einer Länge und einer Breite, das sich auf seiner Straße bewegt.
use crate::world::World;
use glam::{Vec2, Vec3};
use skald_drive::{pilot::Other, track::Road};

/// So weit voraus und zurück, Meter
const AHEAD: f32 = 70.0;
const BEHIND: f32 = 20.0;

pub(super) fn near(w: &World, id: u32, r: &Road, me: f32, mind: &[u32]) -> Vec<Other> {
    let Some(at) = w.car(id).map(|v| v.car.origin()) else { return vec![] };
    // Ort, Tempo, Blick, halbe Länge und Breite
    let place = |p: Vec3, vel: Vec3, ahead: Vec2, half: Vec2| {
        if p.distance_squared(at) > AHEAD * AHEAD {
            return None;
        }
        let q = r.place(p)?;
        let c = r.at(q.s);
        if q.t.abs() > c.half + 3.0 || !(-BEHIND..AHEAD).contains(&r.gap(me, q.s)) {
            return None;
        }
        // Quer geparkt ist es kürzer und breiter
        let (along, across) = (ahead.dot(c.t).abs(), ahead.perp_dot(c.t).abs());
        let half = Vec2::new(half.x * along + half.y * across, half.x * across + half.y * along);
        Some(Other { s: q.s, t: q.t, v: Vec2::new(vel.x, vel.z).dot(c.t), half, lead: 0.0 })
    };
    let cars =
        w.garage.iter().flat_map(|g| &g.cars).filter(|(o, v)| **o != id && v.ghost <= 0.0).filter_map(|(_, v)| {
            let f = v.car.forward();
            let half = Vec2::new(v.make.desc.size[0], v.make.desc.size[1]) * 0.5;
            place(v.car.origin(), v.car.s.vel, Vec2::new(f.x, f.z).normalize_or(Vec2::Y), half)
        });
    let people = mind.iter().filter_map(|id| w.get(*id)).filter_map(|e| {
        let vel = e.char.as_ref().map_or(Vec3::ZERO, |c| c.vel);
        place(e.pos, vel, Vec2::Y, Vec2::splat(0.4))
    });
    cars.chain(people).collect()
}
