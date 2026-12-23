//! `entity.car`: Pedale, Messwerte, Runden und der Fahrer eines Autos. `world:track()` beschreibt die Strecke.
use super::{
    R,
    access::{V3, attempt, with},
    entity::{Ent, handle},
    error::bad,
};
use crate::{
    cars::{Driver, Vehicle, put_back},
    scene::quat_deg,
    world::World,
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
        value(f, "steer", |v| v.car.pedals.steer, |v, x: f32| {
            v.car.pedals.steer = if x.is_finite() { x.clamp(-1.0, 1.0) } else { 0.0 }
        });
        value(f, "gear", |v| v.car.s.gear, |v, x| v.car.shift_to_gear(x));
        value(f, "auto", |v| v.car.auto, |v, x| v.car.auto = x);
        value(f, "held", |v| v.held, |v, x| v.held = x);
        value(f, "ghost", |v| v.ghost > 0.0, |v, x: bool| v.ghost = if x { 1e9 } else { 0.0 });
        f.add_field_method_get("help", |lua, _| with(lua, |w| w.garage.as_ref().map_or(0.5, |g| g.help)));
        f.add_field_method_set("help", |lua, t, x: f32| change(lua, t, |v| v.car.help = Help::level(unit(x))));
        value(f, "abs", |v| v.car.help.abs, |v, x| v.car.help.abs = unit(x));
        value(f, "traction", |v| v.car.help.traction, |v, x| v.car.help.traction = unit(x));
        value(f, "stability", |v| v.car.help.stability, |v, x| v.car.help.stability = unit(x));
        value(f, "steer_help", |v| v.car.help.steer, |v, x| v.car.help.steer = unit(x));

        info(f, "speed", |v| v.car.speed());
        info(f, "kmh", |v| v.car.speed() * 3.6);
        f.add_field_method_get("entity", |lua, t| handle(lua, t.0));
        info(f, "pos", |v| V3(v.car.origin()));
        info(f, "turn", |v| v.car.s.rot.to_array());
        info(f, "forward", |v| V3(v.car.s.rot * Vec3::NEG_Z));
        info(f, "right", |v| V3(v.car.s.rot * Vec3::X));
        info(f, "up", |v| V3(v.car.s.rot * Vec3::Y));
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
        info(f, "wheel_turn", |v| v.car.s.steer.to_degrees() * v.make.desc.steering.turns * 180.0 / v.make.desc.steering.lock);
        info(f, "abs_works", |v| v.car.out.abs);
        info(f, "traction_works", |v| v.car.out.traction);
        info(f, "airborne", |v| v.car.s.air);
        info(f, "damage", |v| v.damage);
        info(f, "draft", |v| v.draft);
        info(f, "make", |v| v.make.name.clone());
        info(f, "title", |v| if v.make.desc.title.is_empty() { v.make.name.clone() } else { v.make.desc.title.clone() });
        info(f, "size", |v| {
            let [l, w, h] = v.make.desc.size;
            V3(Vec3::new(w, h, l))
        });
        info(f, "eyes", |v| V3(v.make.desc.eyes()));
        f.add_field_method_get("wheels", wheels);
        laps(f);
        f.add_field_method_get("driver", |lua, t| {
            let m = see(lua, t, |v| v.driver.as_ref().map(|d| d.pilot.mood.clone()))?;
            m.map(|m| lua.to_value(&m)).transpose()
        });
        f.add_field_method_set("driver", |lua, t, o: Option<Table>| {
            let mood = o.map(|o| lua.from_value::<Mood>(Value::Table(o))).transpose()?;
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
        m.add_method("point", |lua, t, p: V3| see(lua, t, |v| V3(v.car.origin() + v.car.s.rot * p.0)));
        m.add_method("shift", |lua, t, by: i32| {
            change(lua, t, |v| {
                let to = v.car.s.gear + by;
                v.car.shift_to_gear(to);
            })
        });
        m.add_method("place", |lua, t, (p, yaw, speed): (V3, Option<f32>, Option<f32>)| {
            let set = attempt(lua, |w| {
                let Some(v) = w.car_mut(t.0) else { return bad("the car no longer exists") };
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
                let Some(road) = w.garage.as_ref().and_then(|g| g.track.clone()) else { return bad("there is no track") };
                let Some(v) = w.car_mut(t.0) else { return bad("the car no longer exists") };
                let (s, across) = road.road.slot(k.max(1) - 1);
                let (pos, rot) = road.road.pose(s - v.make.desc.size[0] * 0.5, across);
                v.car.place(pos, rot, 0.0);
                v.lap = Lap::default();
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
            let s = see(lua, t, |v| Moving { car: v.car.s.clone(), lap: v.lap.clone(), damage: v.damage })?;
            lua.to_value(&s)
        });
        m.add_method("restore", |lua, t, s: Table| {
            let s: Moving = lua.from_value(Value::Table(s))?;
            change(lua, t, |v| (v.car.s, v.lap, v.damage) = (s.car, s.lap, s.damage))?;
            with(lua, |w| settle(w, t.0))
        });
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
/// Runden und Ort auf der Strecke
fn laps<F: UserDataFields<CarRef>>(f: &mut F) {
    info(f, "lap", |v| v.lap.lap);
    info(f, "sector", |v| v.lap.sector + 1);
    info(f, "lap_time", |v| v.lap.time);
    info(f, "best", |v| v.lap.best);
    info(f, "last", |v| v.lap.last);
    info(f, "total", |v| v.lap.total);
    info(f, "wrong_way", |v| v.lap.wrong_way);
    info(f, "across", |v| v.place.map(|p| p.t));
    f.add_field_method_get("along", |lua, t| {
        with(lua, |w| {
            let g = w.garage.as_ref()?;
            Some(g.road()?.from_start(g.cars.get(&t.0)?.place?.s))
        })
    });
    f.add_field_method_get("off_track", |lua, t| {
        with(lua, |w| {
            let Some((r, v)) = w.garage.as_ref().and_then(|g| Some((g.road()?, g.cars.get(&t.0)?))) else { return false };
            let half = v.make.desc.size[1] * 0.5;
            v.place.is_none_or(|p| p.t.abs() > r.at(p.s).half + half + 0.8)
        })
    });
}
fn wheels(lua: &Lua, t: &CarRef) -> R<Table> {
    let all = attempt(lua, |w| {
        let Some(g) = &w.garage else { return bad("the car no longer exists") };
        let Some(v) = g.cars.get(&t.0) else { return bad("the car no longer exists") };
        let name = |o: &skald_drive::car::WheelOut| o.touching.then(|| g.surfaces.name(o.surface).to_string());
        Ok([0, 1, 2, 3].map(|i| {
            let (o, s, a) = (v.car.out.wheels[i], v.car.s.wheels[i], v.make.desc.axle(i));
            let share = (s.travel + a.travel[1]) / (a.travel[0] + a.travel[1]).max(0.01);
            (o, s, share.clamp(0.0, 1.0), name(&o), v.car.wheel_pose(i, false).0)
        }))
    })?;
    let list = lua.create_table()?;
    for (o, s, travel, surface, pos) in all {
        let r = lua.create_table()?;
        (r.set("load", o.load)?, r.set("slip", o.slip)?, r.set("slide", o.slide)?, r.set("angle", o.angle)?);
        (r.set("heat", s.heat.core)?, r.set("skin", s.heat.skin)?, r.set("wear", s.heat.wear)?);
        (r.set("surface", surface)?, r.set("wet", o.wet)?, r.set("touching", o.touching)?);
        (r.set("travel", travel)?, r.set("spin", s.spin)?, r.set("pos", V3(pos))?, r.set("kick", o.kick)?);
        list.push(r)?;
    }
    Ok(list)
}

pub(super) fn fields<F: UserDataFields<Ent>>(f: &mut F) {
    f.add_field_method_get("car", |lua, t| with(lua, |w| w.car(t.0).map(|_| CarRef(t.0))));
}
pub(super) fn methods<M: UserDataMethods<Ent>>(m: &mut M) {
    // Drehung als Quaternion, wie `car.turn` sie liefert. Für Geister
    m.add_method("turn_to", |lua, t, (x, y, z, w): (f32, f32, f32, f32)| {
        let q = Quat::from_xyzw(x, y, z, w);
        let q = if q.length_squared() > 1e-6 { q.normalize() } else { Quat::IDENTITY };
        with(lua, |w| w.get_mut(t.0).map_or((), |e| e.rot = q))
    });
}
/// Was `world` über die Strecke weiß
pub(super) fn track(lua: &Lua) -> R<Option<Table>> {
    let all = with(lua, |w| {
        let g = w.garage.as_ref()?;
        let r = g.road()?;
        let (name, t) = (g.track.as_ref()?.name.clone(), r.desc.title.clone());
        Some((name, t, r.len, r.desc.closed, r.sectors(), r.desc.grid.slots, r.corners().len()))
    })?;
    let Some((name, title, len, closed, sectors, slots, corners)) = all else { return Ok(None) };
    let t = lua.create_table()?;
    (t.set("title", if title.is_empty() { name.clone() } else { title })?, t.set("name", name)?, t.set("length", len)?);
    (t.set("closed", closed)?, t.set("sectors", sectors)?, t.set("slots", slots)?, t.set("corners", corners)?);
    Ok(Some(t))
}
/// Stelle auf der Straße: Ort, Blickrichtung in Grad, halbe Breite
pub(super) fn track_at(lua: &Lua, along: f32, across: f32) -> R<(Option<V3>, Option<f32>, Option<f32>)> {
    with(lua, |w| {
        let Some(r) = w.garage.as_ref().and_then(|g| g.road()) else { return (None, None, None) };
        let s = r.wrap(along + r.start);
        let (p, q) = r.pose(s, across);
        (Some(V3(p)), Some(q.to_euler(EulerRot::YXZ).0.to_degrees()), Some(r.at(s).half))
    })
}
/// Felder eines Ereignisses so nennen, wie es in docs/en/cars.md steht
pub(super) fn describe(kind: &str, t: &Table, by: u32) -> R<()> {
    let value: f32 = t.get("value")?;
    let name: String = t.get("name")?;
    match kind {
        "crash" => {
            let n: Vec<f32> = name.split(' ').filter_map(|x| x.parse().ok()).collect();
            t.set("normal", V3(if n.len() == 3 { Vec3::new(n[0], n[1], n[2]) } else { Vec3::Y }))?;
            (t.set("speed", value)?, t.set("with", t.get::<Value>("by")?)?);
        }
        "part" => (t.set("speed", value)?, t.set("thing", t.get::<Value>("by")?)?).0,
        "lap" => {
            (t.set("time", value)?, t.set("best", name == "best")?, t.set("lap", by)?);
            t.set("by", Value::Nil)?;
        }
        "sector" => {
            (t.set("time", value)?, t.set("gap", name.parse::<f32>().ok())?, t.set("sector", by)?);
            t.set("by", Value::Nil)?;
        }
        _ => {}
    }
    Ok(())
}
