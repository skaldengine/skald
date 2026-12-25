//! Ein Bild für alle Autos: Fahrer denken, jedes Auto rechnet seine kleinen Schritte, dann stößt die Engine sie an
//! Wände und aneinander.
use super::{Assist, Garage, back::put_ahead, pace::Going};
use crate::world::{Event, World};
use glam::{Vec2, Vec3};
use skald_drive::{G, pilot::Other, track::Mark};
use std::sync::Arc;

impl World {
    /// Vor dem Schritt der Physik
    pub(crate) fn drive_cars(&mut self) {
        self.tend_traffic();
        let Some(mut g) = self.garage.take() else { return };
        if self.dt > 1e-5 && !g.cars.is_empty() {
            g.playback();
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
                g.spills(self);
                g.laps(self);
                g.dry_line(self);
                g.trace(self);
                g.press(self);
                g.write(self.time);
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
        let film = self.plays();
        for (id, v) in &mut self.cars {
            let Some(e) = w.get(*id) else { continue };
            // Aus einem Skript kann auch kommen, was kein Ort ist
            if !e.pos.is_finite() || !e.rot.is_finite() || e.rot.length_squared() < 1e-6 {
                continue;
            }
            if v.led {
                if !film {
                    v.car.follow(e.pos, e.rot.normalize(), w.dt);
                }
                continue;
            }
            let there = |(p, q): (Vec3, glam::Quat)| e.pos.distance_squared(p) <= 1e-4 && e.rot.dot(q).abs() >= 0.99999;
            if !there((v.car.origin(), v.car.s.rot)) && !there(v.pose()) {
                v.car.place(e.pos, e.rot.normalize(), 0.0);
                v.lap.moved();
            }
        }
    }
    /// Pedale der Fahrer ohne Mensch
    fn drivers(&mut self, w: &World) {
        let Some(t) = self.track.clone() else { return };
        if self.cars.values().all(|v| v.driver.is_none() && v.guide.is_none()) {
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
                let along = Vec2::new(v.car.s.vel.x, v.car.s.vel.z).dot(d);
                Some((*id, Other { s: p.s, t: p.t, v: along, half, lead: v.lap.total }))
            })
            .collect();
        let going = Going::new(&self.surfaces, r, self.damp.as_deref(), w);
        for (id, v) in &mut self.cars {
            v.tend_guide(&going);
            let (Some(line), Some(old)) = (v.line.clone(), v.driver.as_ref().filter(|_| !v.led)) else { continue };
            let basis = going.basis(v, old.pilot.mood.use_of_grip());
            let new = Going::stale(&basis, &old.basis).then(|| Arc::new(going.pace(v, &line, &basis)));
            let Some(d) = v.driver.as_mut() else { continue };
            if let Some(p) = new {
                (d.pace, d.basis) = (p, basis);
            }
            let me = v.place.map_or(0.0, |p| p.s);
            let near: Vec<Other> = all
                .iter()
                .filter(|(o, p)| o != id && (-40.0..230.0).contains(&r.gap(me, p.s)))
                .map(|(_, p)| Other { lead: p.lead - v.lap.total, ..*p })
                .collect();
            v.car.pedals = d.pilot.drive(&v.car, r, &line, &d.pace, &near, w.dt);
            // Aussichtslos: zurück auf die Straße
            if d.pilot.lost > 9.0 && !v.held {
                d.pilot.lost = 0.0;
                let by = d.again(r, me);
                put_ahead(v, r, by);
            }
        }
    }
    fn slipstream(&mut self) {
        let all: Vec<_> =
            self.cars.iter().map(|(id, v)| (*id, v.car.s.pos.as_vec3(), v.car.s.vel, v.make.desc.aero.draft)).collect();
        // Den Sog eines vorausgesehenen Autos kennt der Server besser
        for (id, v) in self.cars.iter_mut().filter(|c| c.1.ahead.as_ref().is_none_or(|a| !a.guess)) {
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
    fn laps(&mut self, w: &mut World) {
        let film = self.plays();
        let Some(t) = &self.track else { return };
        for (id, v) in &mut self.cars {
            v.place = t.road.place(v.car.origin());
            // Diese Runden sind schon gezählt
            if film {
                continue;
            }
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
            let (real, (pos, rot)) = ((v.car.s.pos, v.car.s.rot), v.pose());
            let Some(e) = w.get(*id) else { continue };
            let jumped = e.prev.w_axis.truncate().distance(pos) > 8.0;
            let (seen, scale) = (e.visible, e.scale);
            if (jumped || !w.stands(*id, pos, rot, seen))
                && let Some(e) = w.get_mut(*id)
            {
                (e.pos, e.rot) = (pos, rot);
                if jumped {
                    e.prev = e.xform();
                }
            }
            // Räder und Innenraum gleiten mit
            let glides = rot != real.1 || pos != v.car.origin();
            if glides {
                v.car.shift_to(pos, rot);
            }
            for i in 0..4 {
                for (thing, turning) in [(v.wheels[i], true), (v.calipers[i], false)] {
                    let (at, turn) = v.car.wheel_pose(i, turning);
                    let same = !jumped && w.stands(thing, at, turn, seen);
                    if thing > 0
                        && !(same && w.get(thing).is_some_and(|e| e.scale == scale))
                        && let Some(e) = w.get_mut(thing)
                    {
                        (e.pos, e.rot) = (at, turn);
                        (e.visible, e.scale) = (seen, scale);
                        if jumped {
                            e.prev = e.xform();
                        }
                    }
                }
            }
            v.parts.iter().for_each(|p| p.show(w, pos, rot, seen));
            v.cabin.show(w, &v.make.desc, &v.car, seen, jumped);
            v.belts.show(w, &v.car, seen, jumped);
            v.show_scars(w, *id);
            if glides {
                (v.car.s.pos, v.car.s.rot) = real;
            }
        }
    }
}
/// Beschleunigung durch Stöße, die noch als Fahren gilt
pub(super) const SOFT: f32 = G * 0.05;
