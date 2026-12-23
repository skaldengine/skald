//! Aus Ecken wird eine Straße, die nur dieser Fahrer sieht: geglättet, und so breit, wie das Netz Platz lässt.
use super::{
    super::super::{
        R,
        error::{bad, err},
    },
    Opts,
};
use crate::world::World;
use glam::{Vec2, Vec3};
use skald_drive::{
    pilot::{Mood, Pilot},
    track::{Line, Pace, Road, Skill, TrackDesc, line, pace},
};
use std::fmt::Write;

/// Abstand der Punkte. So viele Runden mit 1‑2‑1 machen aus einer rechtwinkligen Ecke einen Bogen von gut 5 m
const STEP: f32 = 2.5;
const ROUNDS: usize = 16;
/// Glätten schneidet Ecken ab, deshalb rücken sie vorher so weit nach außen
const PUSH: f32 = 2.4;
/// Weiter zur Seite weicht er niemandem aus, Meter neben der Mitte
const WIDE: f32 = 5.0;
/// Alle so viele Stationen wird nachgesehen, wie viel Platz da ist
const LOOK: usize = 3;

pub(super) struct Way {
    pub road: Road,
    pub line: Line,
    pub pace: Pace,
    pub pilot: Pilot,
}

/// Aus Ecken ein Weg, den ein Auto fahren kann. Er beginnt hinter dem Auto und führt erst einmal geradeaus
fn rounded(from: Vec3, ahead: Vec3, corners: &[Vec3]) -> Vec<Vec3> {
    let flat = |v: Vec3| v.with_y(0.0).normalize_or_zero();
    let mut p = vec![from - ahead * 4.0, from, from + ahead * 3.0];
    for q in corners {
        if q.distance(from) > 5.0 && q.distance(p[p.len() - 1]) > 0.5 {
            p.push(*q);
        }
    }
    let bends: Vec<Vec3> = p.windows(3).map(|w| flat(w[2] - w[1]) - flat(w[1] - w[0])).collect();
    let last = p.len() - 1;
    for i in 3..last {
        p[i] -= bends[i - 1] * PUSH;
    }
    let (mut out, mut at) = (vec![p[0]], STEP);
    for w in p.windows(2) {
        let d = w[0].distance(w[1]);
        while at <= d {
            out.push(w[0].lerp(w[1], at / d));
            at += STEP;
        }
        at -= d;
    }
    if out[out.len() - 1].distance(p[last]) < 0.8 {
        out.pop();
    }
    out.push(p[last]);
    for _ in 0..ROUNDS {
        let old = out.clone();
        for i in 3..out.len().max(4) - 1 {
            out[i] = (old[i - 1] + old[i] * 2.0 + old[i + 1]) * 0.25;
        }
    }
    out
}

pub(super) fn build(w: &mut World, id: u32, corners: &[Vec3], o: &Opts, net: Option<usize>) -> R<Way> {
    let Some(seed) = w.garage.as_mut().map(|g| g.dice()) else { return bad("there are no cars in this scene") };
    let Some(g) = &w.garage else { return bad("there are no cars in this scene") };
    let Some(v) = g.cars.get(&id) else { return bad("the car no longer exists") };
    let (size, forward) = (v.make.desc.size, v.car.forward().with_y(0.0).normalize_or(Vec3::NEG_Z));
    let way = rounded(v.car.origin(), forward, corners);
    if way.len() < 6 {
        return bad("car:course: the way ends right beside the car, there is nothing to drive");
    }
    let mut points = String::new();
    for p in &way {
        writeln!(points, "{:.3} {:.3} {:.3}", p.x, p.z, w.below(p.x, p.z, p.y + 1.0).y).ok();
    }
    let desc = TrackDesc {
        closed: false,
        width: o.width.unwrap_or(size[1] + 1.6).max(size[1] + 0.6),
        points,
        columns: "x z y".into(),
        surface: o.surface.clone(),
        verge: o.surface.clone(),
        ..Default::default()
    };
    let mut road = Road::new(&desc, &g.surfaces, &|_, _| 0.0).map_err(err)?;
    // Die Linie bleibt in der Mitte. Breiter wird die Straße erst danach, nur zum Ausweichen
    let line = line::best(&road, size[1] * 0.5 + 0.2);
    if let Some(net) = net {
        widen(w, &mut road, net);
    }
    let mood = Mood { level: o.level, mistakes: o.mistakes, ..Default::default() };
    let s = g.surfaces.get(g.surfaces.find(&o.surface).unwrap_or(0));
    let hold = s.grip * (1.0 + (v.car.tyres[0].desc.loose - 1.0) * s.loose) * v.car.condition();
    let skill = Skill::of(&v.make.desc, &v.car.tyres.each_ref().map(|t| t.desc.clone()), w.weather.wet.min(1.0));
    let pace = pace(&line, &skill, mood.use_of_grip(), &|_| hold);
    Ok(Way { road, line, pace, pilot: Pilot::new(mood, seed) })
}
/// Wie weit es vom Ort bis zu einer Strecke ist, von oben gesehen
fn beside(p: Vec3, (a, b): (Vec3, Vec3)) -> f32 {
    let (p, a, b) = (Vec2::new(p.x, p.z), Vec2::new(a.x, a.z), Vec2::new(b.x, b.z));
    let d = b - a;
    p.distance(a + d * ((p - a).dot(d) / d.length_squared().max(1e-6)).clamp(0.0, 1.0))
}
/// So breit, wie Mauern und Abgründe es erlauben. Vom Rand des Netzes bis dorthin ist es noch dessen Radius
fn widen(w: &World, road: &mut Road, net: usize) {
    let Some(net) = w.ai.nav.as_ref().and_then(|n| n.nets.get(net)) else { return };
    let mut walls = vec![];
    let mut free = |p: Vec3| {
        let Some(s) = net.mesh.nearest(p, 1.0, 1.5) else { return 0.0 };
        net.mesh.walls(s, WIDE, &mut walls);
        walls.iter().map(|e| beside(p, *e)).fold(WIDE, f32::min) + net.desc.radius - 0.3
    };
    let room: Vec<f32> = road.list.iter().step_by(LOOK).map(|s| free(s.p)).collect();
    for (i, s) in road.list.iter_mut().enumerate() {
        let k = i / LOOK;
        s.half = s.half.max(room[k].min(room[(k + 1).min(room.len() - 1)]).min(WIDE));
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn a_corner_becomes_a_bend_a_car_can_take() {
        let corners = [Vec3::new(0.0, 0.0, -40.0), Vec3::new(40.0, 0.0, -40.0)];
        let way = rounded(Vec3::ZERO, Vec3::NEG_Z, &corners);
        assert_eq!((way[0], way[way.len() - 1]), (Vec3::Z * 4.0, corners[1]));
        for w in way.windows(3) {
            let (a, b) = ((w[1] - w[0]).normalize(), (w[2] - w[1]).normalize());
            let radius = w[0].distance(w[2]) * 0.5 / a.angle_between(b).max(1e-6);
            assert!(radius > 5.0, "{radius} m at {}", w[1]);
        }
        // Es bleibt nahe an der Ecke, statt sie weit abzuschneiden
        let near = way.iter().map(|p| p.distance(corners[0])).fold(f32::MAX, f32::min);
        assert!(near < 1.6, "{near} m");
    }
    #[test]
    fn the_distance_to_a_wall_is_measured_from_above() {
        let wall = (Vec3::new(-2.0, 5.0, 3.0), Vec3::new(2.0, 0.0, 3.0));
        assert!((beside(Vec3::new(1.0, 0.0, 0.0), wall) - 3.0).abs() < 1e-5);
        assert!((beside(Vec3::new(6.0, 0.0, 0.0), wall) - 5.0).abs() < 1e-5);
    }
}
