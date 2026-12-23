//! `car:course(points)`: der Fahrer aus `skald-drive` auf einem eigenen Weg statt auf der Strecke der Szene. Der Weg
//! ist eine Reihe von Ecken, etwa aus `nav:path`. Daraus wird eine Straße, die nur er sieht.
use super::{
    super::{
        R,
        access::{V3, attempt, table_or},
        error::{bad, err},
    },
    CarRef,
};
use crate::world::World;
use glam::Vec3;
use mlua::{Table, UserData, UserDataFields, UserDataMethods};
use serde::Deserialize;
use skald_drive::{
    Pedals,
    pilot::{Mood, Pilot},
    track::{Line, Pace, Road, Skill, TrackDesc, line, pace},
};
use std::fmt::Write;

/// Abstand der Punkte. So viele Runden mit 1‑2‑1 machen aus einer rechtwinkligen Ecke einen Bogen von gut 5 m
const STEP: f32 = 2.5;
const ROUNDS: usize = 16;
/// Glätten schneidet Ecken ab, deshalb rücken sie vorher so weit nach außen
const PUSH: f32 = 2.4;
/// Womit er vor dem Ende bremst, m/s²
const CALM: f32 = 3.0;

#[derive(Deserialize)]
#[serde(default, deny_unknown_fields)]
struct Opts {
    level: f32,
    mistakes: f32,
    /// Höchstens so schnell, m/s
    pace: f32,
    width: Option<f32>,
    surface: String,
}
impl Default for Opts {
    fn default() -> Self {
        Self { level: 0.5, mistakes: 0.0, pace: 100.0, width: None, surface: "gravel".into() }
    }
}
struct Course {
    car: u32,
    road: Road,
    line: Line,
    pace: Pace,
    pilot: Pilot,
    most: f32,
    /// Meter bis zum Ende und neben der Mitte
    left: f32,
    off: f32,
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

fn build(w: &mut World, id: u32, corners: &[Vec3], o: &Opts) -> R<Course> {
    let Some(seed) = w.garage.as_mut().map(|g| g.dice()) else { return bad("there are no cars in this scene") };
    let Some(g) = &w.garage else { return bad("there are no cars in this scene") };
    let Some(v) = g.cars.get(&id) else { return bad("the car no longer exists") };
    let (size, forward) = (v.make.desc.size, (v.car.s.rot * Vec3::NEG_Z).with_y(0.0).normalize_or(Vec3::NEG_Z));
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
    let road = Road::new(&desc, &g.surfaces, &|_, _| 0.0).map_err(err)?;
    let line = line::best(&road, size[1] * 0.5 + 0.2);
    let mood = Mood { level: o.level, mistakes: o.mistakes, ..Default::default() };
    let s = g.surfaces.get(g.surfaces.find(&o.surface).unwrap_or(0));
    let hold = s.grip * (1.0 + (v.car.tyres[0].desc.loose - 1.0) * s.loose) * v.car.condition();
    let skill = Skill::of(&v.make.desc, &v.car.tyres.each_ref().map(|t| t.desc.clone()), w.weather.wet.min(1.0));
    let pace = pace(&line, &skill, mood.use_of_grip(), &|_| hold);
    let left = road.len;
    Ok(Course { car: id, road, line, pace, pilot: Pilot::new(mood, seed), most: o.pace, left, off: 0.0 })
}

impl Course {
    /// Ein Schritt. Rückgabe: Meter bis zum Ende
    fn drive(&mut self, w: &mut World, dt: f32) -> R<f32> {
        let Some(v) = w.car_mut(self.car) else { return Ok(0.0) };
        match self.road.place(v.car.origin()) {
            Some(p) => (self.left, self.off) = (self.road.len - p.s, p.t),
            // Hinter dem Ende
            None if self.left < 4.0 => self.left = 0.0,
            None => {}
        }
        let most = (2.0 * CALM * (self.left - 1.5).max(0.0)).sqrt().min(self.most);
        v.car.pedals = if most < 0.6 {
            let brake = if v.car.speed() > 0.5 { 0.6 } else { 0.0 };
            Pedals { brake, hand: 1.0, steer: v.car.pedals.steer, pilot: true, ..Default::default() }
        } else {
            self.pilot.mood.pace = Some(most);
            self.pilot.drive(&v.car, &self.road, &self.line, &self.pace, &[], dt)
        };
        Ok(self.left)
    }
}
impl UserData for Course {
    fn add_fields<F: UserDataFields<Self>>(f: &mut F) {
        f.add_field_method_get("left", |_, c| Ok(c.left));
        f.add_field_method_get("off", |_, c| Ok(c.off));
        f.add_field_method_get("length", |_, c| Ok(c.road.len));
        // Sekunden, seit denen er nicht mehr weiterkommt
        f.add_field_method_get("lost", |_, c| Ok(c.pilot.lost));
        f.add_field_method_get("pace", |_, c| Ok(c.most));
        f.add_field_method_set("pace", |_, c, v: f32| {
            c.most = v.max(0.0);
            Ok(())
        });
    }
    fn add_methods<M: UserDataMethods<Self>>(m: &mut M) {
        m.add_method_mut("drive", |lua, c, dt: f32| attempt(lua, |w| c.drive(w, dt)));
        // Wo der Weg nach `s` Metern ist
        m.add_method("at", |_, c, s: f32| Ok(V3(c.road.at(s).p)));
    }
}
pub(super) fn methods<M: UserDataMethods<CarRef>>(m: &mut M) {
    m.add_method("course", |lua, t, (points, o): (Vec<V3>, Option<Table>)| {
        let o: Opts = table_or(lua, o)?;
        let corners: Vec<Vec3> = points.into_iter().map(|p| p.0).collect();
        attempt(lua, |w| build(w, t.0, &corners, &o))
    });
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
}
