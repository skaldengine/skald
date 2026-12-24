//! `entity.car`: Pedale, Messwerte, Runden und der Fahrer eines Autos. `world:track()` beschreibt die Strecke.
mod course;
mod stock;
mod tape;
mod track;
mod wheels;
pub(super) use tape::methods as tape;
pub(super) use track::{describe, track, track_at};

use super::{
    R,
    access::{V3, attempt, with},
    entity::{Ent, handle},
    error::bad,
};
use crate::{
    cars::{Driver, Scars, Vehicle, put_back},
    scene::quat_deg,
    world::{Attach, AttachTo, World},
};
use glam::{EulerRot, Quat, Vec3};
use mlua::{FromLua, IntoLua, Lua, LuaSerdeExt, Table, UserData, UserDataFields, UserDataMethods, Value};
use serde::{Deserialize, Serialize};
use skald_drive::{
    car::{Help, State},
    pilot::Mood,
    track::Lap,
};

#[derive(Clone, Copy)]
pub struct CarRef(u32);

/// Alles, was sich an einem Auto bewegt, für Geister und Netz
#[derive(Serialize, Deserialize)]
struct Moving {
    car: State,
    lap: Lap,
    damage: f32,
    #[serde(default)]
    scars: Scars,
}

fn see<T>(lua: &Lua, t: &CarRef, f: impl FnOnce(&Vehicle) -> T) -> R<T> {
    attempt(lua, |w| match w.car(t.0) {
        Some(v) => Ok(f(v)),
        None => bad("the car no longer exists"),
    })
}
fn change<T>(lua: &Lua, t: &CarRef, f: impl FnOnce(&mut Vehicle) -> T) -> R<T> {
    attempt(lua, |w| match w.car_mut(t.0) {
        Some(v) => Ok(f(v)),
        None => bad("the car no longer exists"),
    })
}
/// Feld nur zum Lesen
fn info<F: UserDataFields<CarRef>, T: IntoLua + 'static>(f: &mut F, name: &'static str, get: fn(&Vehicle) -> T) {
    f.add_field_method_get(name, move |lua, t| see(lua, t, get));
}
fn value<F: UserDataFields<CarRef>, T: FromLua + IntoLua + 'static>(
    f: &mut F,
    name: &'static str,
    get: fn(&Vehicle) -> T,
    set: fn(&mut Vehicle, T),
) {
    info(f, name, get);
    f.add_field_method_set(name, move |lua, t, v: T| change(lua, t, |c| set(c, v)));
}
fn unit(v: f32) -> f32 {
    if v.is_finite() { v.clamp(0.0, 1.0) } else { 0.0 }
}

impl UserData for CarRef {
    fn add_fields<F: UserDataFields<Self>>(f: &mut F) {
        value(f, "throttle", |v| v.car.pedals.throttle, |v, x| v.car.pedals.throttle = unit(x));
        value(f, "brake", |v| v.car.pedals.brake, |v, x| v.car.pedals.brake = unit(x));
        value(f, "handbrake", |v| v.car.pedals.hand, |v, x| v.car.pedals.hand = unit(x));
        value(f, "clutch", |v| v.car.pedals.clutch, |v, x| v.car.pedals.clutch = unit(x));
        value(
            f,
            "steer",
            |v| v.car.pedals.steer,
            |v, x: f32| v.car.pedals.steer = if x.is_finite() { x.clamp(-1.0, 1.0) } else { 0.0 },
        );
        value(f, "gear", |v| v.car.s.gear, |v, x| v.car.shift_to_gear(x));
        value(f, "auto", |v| v.car.auto, |v, x| v.car.auto = x);
        value(f, "held", |v| v.held, |v, x| v.held = x);
        value(f, "ghost", |v| v.ghost > 0.0, |v, x: bool| v.ghost = if x { 1e9 } else { 0.0 });
        value(f, "help", |v| v.car.help.overall(), |v, x| v.car.help = Help::level(unit(x)));
        value(f, "abs", |v| v.car.help.abs, |v, x| v.car.help.abs = unit(x));
        value(f, "traction", |v| v.car.help.traction, |v, x| v.car.help.traction = unit(x));
        value(f, "stability", |v| v.car.help.stability, |v, x| v.car.help.stability = unit(x));
        value(f, "steer_help", |v| v.car.help.steer, |v, x| v.car.help.steer = unit(x));

        info(f, "speed", |v| v.car.speed());
        info(f, "kmh", |v| v.car.speed() * 3.6);
        f.add_field_method_get("entity", |lua, t| handle(lua, t.0));
        info(f, "pos", |v| V3(v.pose().0));
        info(f, "turn", |v| v.pose().1.to_array());
        info(f, "forward", |v| V3(v.pose().1 * Vec3::NEG_Z));
        info(f, "right", |v| V3(v.pose().1 * Vec3::X));
        info(f, "up", |v| V3(v.pose().1 * Vec3::Y));
        info(f, "vel", |v| V3(v.car.s.vel));
        info(f, "spin", |v| V3(v.car.s.spin));
        info(f, "rpm", |v| v.car.rpm());
        info(f, "limit", |v| v.make.desc.engine.limit);
        info(f, "boost", |v| v.car.s.boost);
        info(f, "g", |v| V3(v.car.out.g));
        info(f, "slip", |v| v.car.out.wheels.iter().fold(0.0f32, |m, w| m.max(w.slip)));
        info(f, "slide", |v| v.car.out.wheels.iter().fold(0.0f32, |m, w| m.max(w.slide)));
        info(f, "kick", |v| v.car.out.wheels.iter().fold(0.0f32, |m, w| m.max(w.kick)));
        info(f, "angle", |v| {
            let local = v.car.s.rot.inverse() * v.car.s.vel;
            if local.length() < 2.0 { 0.0 } else { local.x.atan2(-local.z).to_degrees() }
        });
        info(f, "align", |v| v.car.out.align);
        info(f, "shifted", |v| v.car.out.shifted);
        info(f, "bang", |v| v.bang);
        info(f, "wheel_turn", |v| {
            v.car.s.steer.to_degrees() * v.make.desc.steering.turns * 180.0 / v.make.desc.steering.lock
        });
        info(f, "abs_works", |v| v.car.out.abs);
        info(f, "traction_works", |v| v.car.out.traction);
        info(f, "airborne", |v| v.car.s.air);
        info(f, "lean", |v| v.car.slant().to_degrees());
        info(f, "fallen", |v| v.car.s.down);
        info(f, "damage", |v| v.damage);
        value(f, "dirt", |v| v.scars.dirt, |v, x| v.scars.dirt = unit(x));
        value(f, "scratches", |v| v.scars.sides, |v, x: [f32; 4]| v.scars.sides = x.map(unit));
        info(f, "draft", |v| v.draft);
        info(f, "make", |v| v.make.name.clone());
        info(
            f,
            "title",
            |v| if v.make.desc.title.is_empty() { v.make.name.clone() } else { v.make.desc.title.clone() },
        );
        info(f, "size", |v| {
            let [l, w, h] = v.make.desc.size;
            V3(Vec3::new(w, h, l))
        });
        value(f, "inside", |v| v.cabin.inside & 1 == 1, |v, x| v.cabin.sit(0, x));
        value(f, "wipers", |v| v.cabin.wipers.want, |v, x: Option<f32>| v.cabin.wipers.want = x.map(unit));
        value(f, "manned", |v| !v.cabin.empty, |v, x: bool| v.cabin.empty = !x);
        value(f, "lights", |v| v.cabin.lights, |v, x| v.cabin.lights = unit(x));
        info(f, "eyes", |v| V3(v.make.desc.eyes()));
        f.add_field_method_get("wheels", wheels::wheels);
        f.add_field_method_get("things", |lua, t| {
            let all: Vec<u32> = see(lua, t, |v| v.things().collect())?;
            all.into_iter().map(|id| handle(lua, id)).collect::<R<Vec<_>>>()
        });
        track::laps(f);
        stock::fields(f);
        f.add_field_method_get("driver", |lua, t| {
            let m = see(lua, t, |v| v.driver.as_ref().map(|d| d.pilot.mood.clone()))?;
            m.map(|m| lua.to_value(&m)).transpose()
        });
        // So schnell will der Fahrer hier sein
        info(f, "wanted", |v| v.driver.as_ref().map(|d| d.pilot.want));
        f.add_field_method_set("driver", |lua, t, o: Option<Table>| {
            let mood = o.map(|o| lua.from_value::<Mood>(Value::Table(o))).transpose()?;
            let all = mood.as_ref().map(|m| [m.level, m.brave, m.mistakes, m.line, m.pace.unwrap_or(0.0)]);
            if all.is_some_and(|a| a.iter().any(|v| !v.is_finite())) {
                return bad("car.driver: every value has to be a number");
            }
            attempt(lua, |w| {
                let Some(g) = &mut w.garage else { return bad("there are no cars in this scene") };
                if mood.is_some() && g.track.is_none() {
                    return bad("a driver needs a road: set track in the scene");
                }
                let seed = g.dice();
                let Some(v) = g.cars.get_mut(&t.0) else { return bad("the car no longer exists") };
                match (mood, &mut v.driver) {
                    (Some(m), Some(d)) => d.pilot.mood = m,
                    (Some(m), None) => v.driver = Some(Driver::new(m, seed)),
                    (None, _) => {
                        v.driver = None;
                        v.car.pedals = Default::default();
                    }
                }
                Ok(())
            })
        });
    }
    fn add_methods<M: UserDataMethods<Self>>(m: &mut M) {
        // Stelle am Auto in der Welt
        m.add_method("point", |lua, t, p: V3| see(lua, t, |v| V3(v.pose().0 + v.pose().1 * p.0)));
        // Die Kamera des Bildes `n` sitzt im Auto
        m.add_method("sit", |lua, t, (n, on): (usize, bool)| change(lua, t, |v| v.cabin.sit(n.max(1) - 1, on)));
        m.add_method("shift", |lua, t, by: i32| {
            change(lua, t, |v| {
                let to = v.car.s.gear + by;
                v.car.shift_to_gear(to);
            })
        });
        m.add_method("place", |lua, t, (p, yaw, speed): (V3, Option<f32>, Option<f32>)| {
            let set = attempt(lua, |w| {
                let Some(v) = w.car_mut(t.0) else { return bad("the car no longer exists") };
                if !p.0.is_finite() || ![yaw, speed].into_iter().flatten().all(f32::is_finite) {
                    return bad("car:place wants a position, an angle and a speed that are numbers");
                }
                let yaw = yaw.unwrap_or_else(|| v.car.s.rot.to_euler(EulerRot::YXZ).0.to_degrees());
                v.car.place(p.0, quat_deg([yaw, 0.0, 0.0]), speed.unwrap_or(0.0));
                v.lap.moved();
                Ok(())
            });
            set?;
            with(lua, |w| settle(w, t.0))
        });
        // Auf einen Startplatz, 1 = ganz vorn
        m.add_method("grid", |lua, t, k: u32| {
            attempt(lua, |w| {
                let Some(road) = w.garage.as_ref().and_then(|g| g.track.clone()) else {
                    return bad("there is no track");
                };
                let Some(v) = w.car_mut(t.0) else { return bad("the car no longer exists") };
                let (s, across) = road.road.slot(k.max(1) - 1);
                let s = s - v.make.desc.size[0] * 0.5;
                let (pos, rot) = road.road.pose(s, across);
                v.car.place(pos, rot, 0.0);
                v.lap = Lap::default();
                // Wer weiter hinten beginnt, hat mehr vor sich: Alle zählen von der Startlinie
                v.lap.total = s - road.road.start;
                if let Some(d) = &mut v.driver {
                    d.afresh();
                }
                settle(w, t.0);
                Ok(())
            })
        });
        m.add_method("reset", |lua, t, ()| {
            with(lua, |w| {
                let Some(road) = w.garage.as_ref().and_then(|g| g.track.clone()) else { return };
                if let Some(v) = w.car_mut(t.0) {
                    put_back(v, &road.road);
                    settle(w, t.0);
                }
            })
        });
        m.add_method("repair", |lua, t, ()| {
            with(lua, |w| {
                if let Some(mut g) = w.garage.take() {
                    g.repair(t.0, w);
                    w.garage = Some(g);
                }
            })
        });
        m.add_method("state", |lua, t, ()| {
            let s =
                see(lua, t, |v| Moving { car: v.car.s.clone(), lap: v.lap.clone(), damage: v.damage, scars: v.scars })?;
            lua.to_value(&s)
        });
        m.add_method("restore", |lua, t, s: Table| {
            let s: Moving = lua.from_value(Value::Table(s))?;
            change(lua, t, |v| {
                let top = v.make.desc.gearbox.gears.len() as i32;
                (v.car.s, v.lap, v.damage, v.scars) = (s.car, s.lap, s.damage, s.scars);
                (v.car.s.gear, v.car.s.next) = (v.car.s.gear.clamp(-1, top), v.car.s.next.clamp(-1, top));
                v.car.mend();
            })?;
            with(lua, |w| settle(w, t.0))
        });
        course::methods(m);
        stock::methods(m);
        // Neu gezählte Runden, für ein neues Rennen
        m.add_method("clear_laps", |lua, t, ()| change(lua, t, |v| v.lap = Lap::default()));
    }
}
/// Das Ding dorthin stellen, wo das Auto jetzt ist
fn settle(w: &mut World, id: u32) {
    let Some(v) = w.car(id) else { return };
    let (pos, rot) = (v.car.origin(), v.car.s.rot);
    if let Some(e) = w.get_mut(id) {
        (e.pos, e.rot) = (pos, rot);
        e.prev = e.xform();
    }
}
pub(super) fn fields<F: UserDataFields<Ent>>(f: &mut F) {
    f.add_field_method_get("car", |lua, t| with(lua, |w| w.car(t.0).map(|_| CarRef(t.0))));
}
pub(super) fn methods<M: UserDataMethods<Ent>>(m: &mut M) {
    // An `body` hängen, so wie `like` gerade zu `own` steht. Für Bilder von Autos
    m.add_method("attach_like", |lua, t, (body, like, own): (Ent, Ent, Ent)| {
        attempt(lua, |w| {
            let (Some(a), Some(b)) = (w.get(like.0), w.get(own.0)) else { return bad("the entity no longer exists") };
            let local = b.xform().inverse() * a.xform();
            if let Some(e) = w.get_mut(t.0) {
                e.attach = Some(Attach { parent: body.0, to: AttachTo::Root, local });
            }
            Ok(())
        })
    });
    // Drehung als Quaternion, wie `car.turn` sie liefert. Für Geister
    m.add_method("turn_to", |lua, t, (x, y, z, w): (f32, f32, f32, f32)| {
        let q = Quat::from_xyzw(x, y, z, w);
        let q = if q.length_squared() > 1e-6 { q.normalize() } else { Quat::IDENTITY };
        with(lua, |w| w.get_mut(t.0).map_or((), |e| e.rot = q))
    });
}
