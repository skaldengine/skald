//! Ein Bild für alle Autos: Fahrer denken, jedes Auto rechnet seine kleinen Schritte, dann stößt die Engine sie an
//! Wände und aneinander.
use super::{Assist, Driver, Garage, Vehicle, floor::Floor, turf};
use crate::{
    land::Country,
    phys::spin_between,
    world::{Event, World},
};
use glam::{Vec2, Vec3, Vec3Swizzles};
use skald_drive::{
    Air, G, Pedals,
    pilot::Other,
    track::{Mark, Skill, pace},
};
use std::{
    cell::{Cell, RefCell},
    collections::BTreeSet,
    sync::Arc,
};

/// So nah dürfen Autos an festen Dingen sein, bevor Räder danach tasten
const REACH: f32 = 1.2;

impl World {
    /// Vor dem Schritt der Physik
    pub(crate) fn drive_cars(&mut self) {
        let Some(mut g) = self.garage.take() else { return };
        if self.dt > 1e-5 && !g.cars.is_empty() {
            g.follow_things(self);
            g.drivers(self);
            g.slipstream();
            g.roll(self);
        }
        self.garage = Some(g);
    }
    /// Nach dem Schritt der Physik: Stöße, Runden, Räder, Klang und Spuren
    pub(crate) fn driven(&mut self) {
        let Some(mut g) = self.garage.take() else { return };
        if !g.cars.is_empty() {
            if self.dt > 1e-5 {
                g.crashes(self);
                g.laps(self);
                g.trace(self);
            }
            g.show(self);
            g.sing(self);
        }
        self.garage = Some(g);
    }
}

impl Garage {
    pub fn set_help(&mut self, a: Assist) {
        self.help = a.help();
    }
    /// Skript oder Editor haben ein Auto woandershin gestellt
    fn follow_things(&mut self, w: &World) {
        self.cars.retain(|id, _| w.index(*id).is_some());
        for (id, v) in &mut self.cars {
            let Some(e) = w.get(*id) else { continue };
            if e.pos.distance_squared(v.car.origin()) > 1e-4 || e.rot.dot(v.car.s.rot).abs() < 0.99999 {
                v.car.place(e.pos, e.rot.normalize(), 0.0);
                v.lap.moved();
            }
        }
    }
    /// Pedale der Fahrer ohne Mensch
    fn drivers(&mut self, w: &World) {
        let Some(t) = self.track.clone() else { return };
        if self.cars.values().all(|v| v.driver.is_none()) {
            return;
        }
        let r = &t.road;
        let all: Vec<(u32, Other)> = self
            .cars
            .iter()
            .filter(|(_, v)| v.ghost <= 0.0)
            .filter_map(|(id, v)| {
                let p = v.place?;
                let d = r.at(p.s).t;
                let half = Vec2::new(v.make.desc.size[0], v.make.desc.size[1]) * 0.5;
                Some((*id, Other { s: p.s, t: p.t, v: Vec2::new(v.car.s.vel.x, v.car.s.vel.z).dot(d), half }))
            })
            .collect();
        for (id, v) in &mut self.cars {
            let Some(line) = &v.line else { continue };
            let Some(d) = &mut v.driver else { continue };
            // Können und Nässe entscheiden, wie schnell die Kurven gehen
            let basis = (d.pilot.mood.use_of_grip(), w.weather.wet.min(1.0));
            if (basis.0 - d.basis.0).abs() > 0.01 || (basis.1 - d.basis.1).abs() > 0.04 {
                let s = self.surfaces.need(&r.desc.surface).map_or(0, |s| s);
                let s = self.surfaces.get(s);
                let hold = s.grip * (1.0 + (v.make.tyres[0].loose - 1.0) * s.loose);
                let skill = Skill::of(&v.make.desc, &v.make.tyres, basis.1);
                (d.pace, d.basis) = (Arc::new(pace(line, &skill, basis.0, &|_| hold)), basis);
            }
            let me = v.place.map_or(0.0, |p| p.s);
            let near: Vec<Other> = all
                .iter()
                .filter(|(o, p)| o != id && (-25.0..110.0).contains(&r.gap(me, p.s)))
                .map(|(_, p)| *p)
                .collect();
            v.car.pedals = d.pilot.drive(&v.car, r, line, &d.pace, &near, w.dt);
            // Aussichtslos: zurück auf die Straße
            if d.pilot.lost > 9.0 && !v.held {
                d.pilot.lost = 0.0;
                put_back(v, &t.road);
            }
        }
    }
    fn slipstream(&mut self) {
        let all: Vec<_> =
            self.cars.iter().map(|(id, v)| (*id, v.car.s.pos.as_vec3(), v.car.s.vel, v.make.desc.aero.draft)).collect();
        for (id, v) in &mut self.cars {
            let at = v.car.s.pos.as_vec3();
            let hole = |(o, p, vel, draft): &(u32, Vec3, Vec3, f32)| {
                let speed = vel.length();
                if o == id || speed < 15.0 {
                    return 0.0;
                }
                let back = -(at - *p).dot(*vel) / speed;
                let side = ((at - *p) + *vel / speed * back).length();
                if !(1.0..60.0).contains(&back) {
                    0.0
                } else {
                    draft * (-back / 22.0).exp() * (-side * side / 2.6).exp()
                }
            };
            v.draft = all.iter().map(hole).fold(0.0, f32::max);
        }
    }
    fn roll(&mut self, w: &mut World) {
        let dt = w.dt;
        let wind = w.wind();
        let soil = self.surfaces.find(ground_name(&w.scene.sound.ground)).unwrap_or(0);
        let land = w.height.as_ref().and_then(|h| h.soil::<Country>());
        let asked = RefCell::new(BTreeSet::new());
        for (id, v) in &mut self.cars {
            v.ghost = (v.ghost - dt).max(0.0);
            match &land {
                None => v.turf.all(soil),
                Some(l) => {
                    let wheels = std::array::from_fn(|i| v.car.wheel_pose(i, false).0.xz());
                    v.turf.feel(wheels, |p| turf::of_land(l, &self.surfaces, &w.book.surfaces, p, soil));
                }
            }
            let c = &mut v.car;
            let wanted = c.pedals;
            if v.held {
                c.pedals = Pedals { hand: 1.0, clutch: 1.0, brake: 0.0, ..wanted };
            }
            let reach = Vec3::splat(v.make.desc.size[0] * 0.5 + REACH + c.s.vel.length() * dt);
            let mid = c.s.pos.as_vec3();
            let floor = Floor {
                road: self.track.as_ref().map(|t| &t.road),
                last: Cell::new(f32::NAN),
                phys: &w.phys,
                height: w.height.as_deref(),
                known: &self.known,
                turf: &v.turf,
                asked: &asked,
                solid: w.phys.solid_in(mid - reach, mid + reach),
                wet: w.weather.wet.clamp(0.0, 1.0),
                puddles: w.weather.puddles,
            };
            let (from, turned) = (c.s.pos, c.s.rot);
            c.step(dt, &floor, &self.surfaces, &Air { wind, draft: v.draft });
            c.pedals = wanted;
            // Mittleres Tempo über die kleinen Schritte: Damit landet der Körper der Engine genau hier
            let vel = ((c.s.pos - from) / dt as f64).as_vec3();
            let spin = spin_between(turned, c.s.rot, dt);
            let origin = (from - (turned * v.make.desc.middle()).as_dvec3()).as_vec3();
            w.phys.car_send(*id, origin, turned, vel, spin);
            v.sent = (c.origin(), c.s.rot, vel, spin);
            v.soil(&self.surfaces, dt);
        }
        // Gewicht auf losen Teilen und Belag neuer Dinge
        for (_, v) in self.cars.iter().filter(|(_, v)| v.car.out.wheels.iter().any(|o| o.who > 0)) {
            for o in v.car.out.wheels.iter().filter(|o| o.touching && o.who > 0) {
                w.phys.load(o.who, o.at, -o.force * dt);
            }
        }
        for who in asked.into_inner() {
            let name =
                w.get(who).and_then(|e| w.surface_of(&w.book.surfaces, e)).map(|i| w.book.surfaces.get(i).name.clone());
            let kind = name.and_then(|n| self.surfaces.find(ground_name(&n))).unwrap_or(0);
            self.known.insert(who, kind);
        }
    }
    fn laps(&mut self, w: &mut World) {
        let Some(t) = &self.track else { return };
        for (id, v) in &mut self.cars {
            v.place = t.road.place(v.car.origin());
            let along = v.place.map_or(0.0, |p| {
                let d = t.road.at(p.s).t;
                Vec2::new(v.car.s.vel.x, v.car.s.vel.z).dot(d)
            });
            let (lap, events) = (v.lap.lap, &mut w.events);
            v.lap.step(&t.road, v.place, along, w.dt, &mut |m| {
                let (kind, name, value, by) = match m {
                    Mark::Sector(k, time, gap) => {
                        ("sector", gap.map_or(String::new(), |g| g.to_string()), time, k as u32)
                    }
                    Mark::Lap(time, best) => ("lap", if best { "best".into() } else { String::new() }, time, lap),
                };
                events.push(Event::Note { kind, who: *id, by, pos: v.car.origin(), name, value });
            });
        }
    }
    /// Dinge dorthin stellen, wo Auto und Räder sind
    pub(super) fn show(&mut self, w: &mut World) {
        for (id, v) in &mut self.cars {
            let (pos, rot) = (v.car.origin(), v.car.s.rot);
            let Some(e) = w.get_mut(*id) else { continue };
            (e.pos, e.rot) = (pos, rot);
            // Umgesetzt: keine Schlieren
            let jumped = e.prev.w_axis.truncate().distance(pos) > 8.0;
            if jumped {
                e.prev = e.xform();
            }
            let (seen, scale) = (e.visible, e.scale);
            for i in 0..4 {
                for (thing, turning) in [(v.wheels[i], true), (v.calipers[i], false)] {
                    if thing > 0
                        && let Some(e) = w.get_mut(thing)
                    {
                        (e.pos, e.rot) = v.car.wheel_pose(i, turning);
                        (e.visible, e.scale) = (seen, scale);
                        if jumped {
                            e.prev = e.xform();
                        }
                    }
                }
            }
            v.parts.iter().for_each(|p| p.show(w, pos, rot, seen));
            v.cabin.show(w, &v.make.desc, &v.car, seen, jumped);
            v.show_scars(w, *id);
        }
    }
}
/// Name eines Belags für Autos zu einem Belag des Klangs
pub(super) fn ground_name(n: &str) -> &str {
    match n {
        "stone" | "tile" | "brick" => "concrete",
        "mud" | "earth" => "dirt",
        "leaves" | "moss" => "grass",
        n => n,
    }
}
/// Zurück auf die Straße, dort wo es sie verlassen hat, ohne Tempo
pub fn put_back(v: &mut Vehicle, r: &skald_drive::track::Road) {
    let at = r.place(v.car.origin()).or(v.place).unwrap_or_default();
    let c = r.at(at.s);
    let room = (c.half - v.make.desc.size[1] * 0.5 - 0.3).max(0.0);
    let (pos, rot) = r.pose(at.s, at.t.clamp(-room, room));
    v.car.place(pos + rot * Vec3::Y * 0.05, rot, 0.0);
    v.lap.moved();
    v.ghost = 2.5;
}
impl Driver {
    pub fn new(mood: skald_drive::pilot::Mood, seed: u64) -> Self {
        Self { pilot: skald_drive::pilot::Pilot::new(mood, seed), pace: Default::default(), basis: (-1.0, 0.0) }
    }
}
/// Beschleunigung durch Stöße, die noch als Fahren gilt
pub(super) const SOFT: f32 = G * 0.05;
