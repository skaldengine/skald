//! `car:course(points)`: der Fahrer aus `skald-drive` auf einem eigenen Weg statt auf der Strecke der Szene. Der Weg
//! ist eine Reihe von Ecken, etwa aus `nav:path`. Fängt er hinter ihm an, wendet er zuerst.
mod near;
mod turn;
mod way;

use super::{
    super::{
        R,
        access::{V3, attempt, table_or},
        entity::Ent,
        error::bad,
        nav::{agent, mesh},
    },
    CarRef,
};
use crate::world::World;
use glam::Vec3;
use mlua::{Table, UserData, UserDataFields, UserDataMethods};
use serde::Deserialize;
use skald_drive::Pedals;
use turn::Turn;
use way::Way;

/// Womit er vor dem Ende bremst, m/s²
const CALM: f32 = 3.0;
/// Weiter führt kein Weg, m
const FAR: f32 = 100_000.0;
/// So lange darf ihn jemand aufhalten, bevor es heißt, er stecke fest
const PATIENCE: f32 = 5.0;

#[derive(Deserialize)]
#[serde(default, deny_unknown_fields)]
struct Opts {
    level: f32,
    mistakes: f32,
    /// Höchstens so schnell, m/s
    pace: f32,
    width: Option<f32>,
    surface: String,
    /// Das Netz, aus dem der Weg stammt. Daraus weiß er, wie viel Platz neben ihm ist
    agent: Option<String>,
}
impl Default for Opts {
    fn default() -> Self {
        Self { level: 0.5, mistakes: 0.0, pace: 100.0, width: None, surface: "gravel".into(), agent: None }
    }
}
pub(in crate::script) struct Course {
    car: u32,
    o: Opts,
    corners: Vec<Vec3>,
    net: Option<usize>,
    /// Solange er wendet, gibt es noch keine Straße
    turn: Option<Turn>,
    way: Option<Way>,
    /// Wen er nicht anfahren soll
    mind: Vec<u32>,
    length: f32,
    /// Meter bis zum Ende und neben der Mitte
    left: f32,
    off: f32,
    /// Sekunden, in denen er steht, obwohl er fahren will
    still: f32,
}

fn build(w: &mut World, id: u32, corners: Vec<Vec3>, o: Opts) -> R<Course> {
    let net = match &o.agent {
        Some(name) => Some(mesh(w, |n, _| agent(n, Some(name.as_str())))?),
        None => None,
    };
    let Some(v) = w.car(id) else { return bad("the car no longer exists") };
    let turn = Turn::new(v, &corners);
    let ends = [v.car.origin()].into_iter().chain(corners.iter().copied()).collect::<Vec<_>>();
    let far = ends.windows(2).map(|p| p[0].distance(p[1])).sum::<f32>();
    let way = if turn.is_none() { Some(way::build(w, id, &corners, &o, net)?) } else { None };
    let length = way.as_ref().map_or(far, |w| w.road.len);
    Ok(Course { car: id, o, corners, net, turn, way, mind: vec![], length, left: length, off: 0.0, still: 0.0 })
}

impl Course {
    /// Ein Schritt. Rückgabe: Meter bis zum Ende
    fn drive(&mut self, w: &mut World, dt: f32) -> R<f32> {
        if w.car(self.car).is_none() {
            return Ok(0.0);
        }
        if let Some(t) = self.turn.as_mut().filter(|_| self.o.pace > 0.0) {
            if let Some(p) = t.step(w, self.car, &self.corners, self.net, &self.mind, dt) {
                self.press(w, p);
                return Ok(self.left);
            }
            self.turn = None;
            // Liegt das Ziel jetzt direkt neben ihm, ist er da
            self.way = way::build(w, self.car, &self.corners, &self.o, self.net).ok();
            (self.length, self.left) = self.way.as_ref().map_or((0.0, 0.0), |y| (y.road.len, y.road.len));
        }
        let (Some(y), Some(v)) = (&mut self.way, w.car(self.car)) else {
            self.press(w, Pedals { hand: 1.0, pilot: true, ..Default::default() });
            return Ok(self.left);
        };
        let place = y.road.place(v.car.origin());
        match place {
            Some(p) => (self.left, self.off) = (y.road.len - p.s, p.t),
            // Hinter dem Ende
            None if self.left < 4.0 => self.left = 0.0,
            None => {}
        }
        let most = (2.0 * CALM * (self.left - 1.5).max(0.0)).sqrt().min(self.o.pace);
        let speed = v.car.speed();
        self.still = if most > 1.0 && speed.abs() < 0.5 {
            self.still + dt
        } else if speed.abs() > 2.0 {
            0.0
        } else {
            self.still
        };
        let p = if most < 0.6 {
            let brake = if speed > 0.5 { 0.6 } else { 0.0 };
            Pedals { brake, hand: 1.0, steer: v.car.pedals.steer, pilot: true, ..Default::default() }
        } else {
            let others = place.map_or(vec![], |p| near::near(w, self.car, &y.road, p.s, &self.mind));
            y.pilot.mood.pace = Some(most);
            y.pilot.drive(&v.car, &y.road, &y.line, &y.pace, &others, dt)
        };
        self.press(w, p);
        Ok(self.left)
    }
    fn press(&self, w: &mut World, p: Pedals) {
        if let Some(v) = w.car_mut(self.car) {
            v.car.pedals = p;
        }
    }
    /// Sekunden, seit denen er nicht mehr weiterkommt
    fn lost(&self) -> f32 {
        if self.turn.as_ref().is_some_and(|t| t.failed) {
            return 99.0;
        }
        self.way.as_ref().map_or(0.0, |y| y.pilot.lost).max(self.still - PATIENCE)
    }
}
impl UserData for Course {
    fn add_fields<F: UserDataFields<Self>>(f: &mut F) {
        f.add_field_method_get("left", |_, c| Ok(c.left));
        f.add_field_method_get("off", |_, c| Ok(c.off));
        f.add_field_method_get("length", |_, c| Ok(c.length));
        f.add_field_method_get("lost", |_, c| Ok(c.lost()));
        f.add_field_method_get("turning", |_, c| Ok(c.turn.is_some()));
        f.add_field_method_get("pace", |_, c| Ok(c.o.pace));
        f.add_field_method_set("pace", |_, c, v: f32| {
            c.o.pace = v.max(0.0);
            Ok(())
        });
    }
    fn add_methods<M: UserDataMethods<Self>>(m: &mut M) {
        m.add_method_mut("drive", |lua, c, dt: f32| attempt(lua, |w| c.drive(w, dt)));
        // Wen er nicht anfahren soll, statt der bisherigen
        m.add_method_mut("mind", |_, c, who: Vec<Ent>| {
            c.mind = who.into_iter().map(|e| e.0).collect();
            Ok(())
        });
        // Wo der Weg nach `s` Metern ist. Solange er wendet, das Ziel
        m.add_method("at", |_, c, s: f32| {
            let end = c.corners.last().copied().unwrap_or_default();
            Ok(V3(c.way.as_ref().map_or(end, |y| y.road.at(s).p)))
        });
    }
}
pub(super) fn methods<M: UserDataMethods<CarRef>>(m: &mut M) {
    m.add_method("course", |lua, t, (points, o): (Vec<V3>, Option<Table>)| {
        let o: Opts = table_or(lua, o)?;
        let corners: Vec<Vec3> = points.into_iter().map(|p| p.0).collect();
        let numbers = [o.level, o.mistakes, o.width.unwrap_or(0.0)];
        if !corners.iter().all(|p| p.is_finite()) || !numbers.iter().all(|v| v.is_finite()) || o.pace.is_nan() {
            return bad("car:course: every point and every option has to be a number");
        }
        attempt(lua, |w| {
            let from = w.car(t.0).map(|v| v.car.origin());
            let ends = from.into_iter().chain(corners.iter().copied()).collect::<Vec<_>>();
            if ends.windows(2).map(|p| p[0].distance(p[1])).sum::<f32>() > FAR {
                return bad("car:course: the way is longer than 100 km");
            }
            build(w, t.0, corners, o)
        })
    });
}
