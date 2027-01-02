use super::{
    R, absent,
    access::{V3, attempt, with},
    beast, character,
    error::{bad, err},
    flat_puppet, flat_thing, lamp, mind, object, physics, quick, traverse,
};
use crate::{
    FLAT,
    scene::{LightDesc, bits, quat_deg},
    world::{Entity, Stance, World},
};
use glam::Vec3;
use mlua::{FromLua, IntoLua, Lua, LuaSerdeExt, Table, UserData, UserDataFields, UserDataMethods, Value};
use std::{cell::RefCell, collections::BTreeMap};

struct Handles(Table, RefCell<Vec<u64>>);

#[derive(Clone, Copy)]
pub struct Ent(pub u32);
impl FromLua for Ent {
    fn from_lua(v: Value, _: &Lua) -> R<Self> {
        match &v {
            Value::UserData(u) => Ok(*u.borrow::<Ent>()?),
            _ => bad(format!("expected an entity, got {}", v.type_name())),
        }
    }
}
pub(super) fn register(lua: &Lua) -> R<()> {
    let (all, weak) = (lua.create_table()?, lua.create_table()?);
    weak.set("__mode", "v")?;
    all.set_metatable(Some(weak))?;
    quick::register(lua, &all)?;
    lua.set_app_data(Handles(all, RefCell::default()));
    Ok(())
}
pub(super) fn handle(lua: &Lua, id: u32) -> R<Value> {
    let t = lua.app_data_ref::<Handles>().unwrap().0.clone();
    let v: Value = t.raw_get(id)?;
    if !v.is_nil() {
        return Ok(v);
    }
    let u = lua.create_userdata(Ent(id))?;
    t.raw_set(id, &u)?;
    quick::remember(lua, &u, id)?;
    note(&mut lua.app_data_ref::<Handles>().unwrap().1.borrow_mut(), id);
    Ok(Value::UserData(u))
}
fn note(given: &mut Vec<u64>, id: u32) {
    let at = id as usize / 64;
    if given.len() <= at {
        given.resize(at + 1, 0);
    }
    given[at] |= 1 << (id % 64);
}
pub(super) fn has_given(lua: &Lua, id: u32) -> bool {
    let bits = lua.app_data_ref::<Handles>().and_then(|h| h.1.borrow().get(id as usize / 64).copied());
    bits.is_some_and(|b| b & (1 << (id % 64)) != 0)
}

pub(super) fn count(lua: &Lua) -> R<usize> {
    lua.gc_collect()?;
    lua.gc_collect()?;
    let t = lua.app_data_ref::<Handles>().unwrap().0.clone();
    Ok(t.pairs::<u32, Value>().count())
}
pub(super) fn handles(lua: &Lua, ids: Vec<u32>) -> R<Vec<Value>> {
    ids.into_iter().map(|id| handle(lua, id)).collect()
}

pub(super) fn info<F: UserDataFields<Ent>, T: IntoLua + 'static>(
    f: &mut F,
    name: &'static str,
    get: fn(Option<&Entity>) -> T,
) {
    f.add_field_method_get(name, move |lua, t| with(lua, |w| get(w.get(t.0))));
}
pub(super) fn field<F: UserDataFields<Ent>, T: FromLua + IntoLua + 'static>(
    f: &mut F,
    name: &'static str,
    get: impl Fn(&Entity) -> R<T> + 'static,
    set: impl Fn(&mut Entity, T) -> R<()> + 'static,
) {
    f.add_field_method_get(name, move |lua, t| {
        attempt(lua, |w| match w.get(t.0) {
            Some(e) => get(e),
            None => bad(format!("'{name}' cannot be read: the entity no longer exists")),
        })
    });
    f.add_field_method_set(name, move |lua, t, v: T| {
        attempt(lua, |w| match w.get_mut(t.0) {
            Some(e) => set(e, v),
            None => bad(format!("'{name}' cannot be set: the entity no longer exists")),
        })
    });
}
fn value<F: UserDataFields<Ent>, T: FromLua + IntoLua + 'static>(
    f: &mut F,
    name: &'static str,
    get: fn(&Entity) -> T,
    set: fn(&mut Entity, T),
) {
    let put = move |e: &mut Entity, v: T| {
        set(e, v);
        Ok(())
    };
    field(f, name, move |e| Ok(get(e)), put);
}

impl UserData for Ent {
    fn add_fields<F: UserDataFields<Self>>(f: &mut F) {
        f.add_field_method_get("id", |_, t| Ok(t.0));
        info(f, "alive", |e| e.is_some());
        info(f, "model", |e| e.map(|e| e.model.clone()).unwrap_or_default());
        f.add_field_method_set("model", |lua, t, v: String| {
            attempt(lua, |w| w.set_model(t.0, &v).map_err(mlua::Error::external))
        });
        info(f, "tags", |e| e.map(|e| e.tags.clone()).unwrap_or_default());
        f.add_field_method_get("parts", |lua, t| match with(lua, |w| w.get(t.0).and_then(|e| e.parts.clone()))? {
            Some(p) => lua.to_value(&*p),
            None => Ok(Value::Nil),
        });
        info(f, "forward", |e| V3(e.map_or(Vec3::NEG_Z, |e| e.rot * Vec3::NEG_Z)));
        info(f, "right", |e| V3(e.map_or(Vec3::X, |e| e.rot * Vec3::X)));
        info(f, "up", |e| V3(e.map_or(Vec3::Y, |e| e.rot * Vec3::Y)));
        f.add_field_method_get("net", |_, t| Ok(super::net::EntNet(t.0)));
        object::fields(f);
        f.add_field_method_get("pos", |lua, t| object::alive(lua, t, "pos", |w| Ok(V3(w.place_now(t.0).pos))));
        f.add_field_method_set("pos", |lua, t, v: V3| {
            object::alive(lua, t, "pos", |w| Ok(w.change_place(t.0, |p| p.pos = v.0)))
        });
        info(f, "smooth_pos", |e| V3(e.map_or(Vec3::ZERO, smooth_pos)));
        value(f, "visible", |e| e.visible, |e, v| e.switch(v));
        value(f, "glow", |e| e.glow, |e, v| e.glow = v);
        value(f, "snow", |e| e.snow, |e, v| e.snow = v);
        value(f, "dissolve", |e| e.dissolve, |e, v| e.dissolve = v);
        value(f, "tint", |e| e.tint, |e, v| e.tint = v);
        value(f, "dirt", |e| e.dirt, |e, v: f32| e.dirt = v.clamp(0.0, 1.0));
        value(f, "dirt_color", |e| V3(e.dirt_color.into()), |e, v| e.dirt_color = v.0.into());
        value(
            f,
            "wet",
            |e| e.wet.max(e.soak[0]),
            |e, v| (e.wet, e.soak) = (0.0, [v, if v > 0.0 { 99.0 } else { 0.0 }]),
        );
        value(f, "climb", |e| e.climb, |e, v| e.climb = v);
        f.add_field_method_get("yaw", |lua, t| object::alive(lua, t, "yaw", |w| Ok(yaw(w, t.0))));
        f.add_field_method_set("yaw", |lua, t, v: f32| object::alive(lua, t, "yaw", |w| Ok(set_yaw(w, t.0, v))));
        value(f, "power", power, |e, v| e.light.get_or_insert_with(LightDesc::default).power = Some(v));
        value(f, "channels", channels, |e, v| e.channels = bits(&v));
        value(f, "mark", |e| e.mark as f32, |e, v: f32| e.mark = v.clamp(0.0, 255.0) as u8);
        value(f, "fire", fire, |e, v| e.fire.get_or_insert_with(Default::default).power = v);
        value(f, "fire_tint", tint, |e, v| e.fire.get_or_insert_with(Default::default).tint = v.0.into());
        value(f, "fire_lean", lean, |e, v| e.fire.get_or_insert_with(Default::default).lean = [v.0.x, v.0.z]);
        flat_thing::fields(f);
        character::fields(f);
        physics::fields(f);
        super::fire::fields(f);
        if FLAT {
            return;
        }
        mind::fields(f);
        super::motion::fields(f);
        beast::fields(f);
        super::car::fields(f);
        super::held::fields(f);
        super::flight::fields(f);
    }
    fn add_methods<M: UserDataMethods<Self>>(m: &mut M) {
        m.add_meta_method("__tostring", |lua, t, ()| {
            with(lua, |w| {
                w.get(t.0).map_or("(removed)".into(), |e| {
                    format!("{}#{}", if e.name.is_empty() { &e.model } else { &e.name }, t.0)
                })
            })
        });
        object::methods(m);
        m.add_method("rotate", |lua, t, (y, x, z): (f32, Option<f32>, Option<f32>)| {
            let rot = quat_deg([y, x.unwrap_or(0.0), z.unwrap_or(0.0)]);
            with(lua, |w| {
                if w.get(t.0).is_some() {
                    w.change_place(t.0, |p| p.rot = rot)
                }
            })
        });
        m.add_method("teleport", |lua, t, (p, yaw): (V3, Option<f32>)| {
            with(lua, |w| {
                w.teleport(t.0, |e, below| teleport(e, below.unwrap_or(p.0), yaw.filter(|_| below.is_none())))
            })
        });
        m.add_method("push", |lua, t, (v, s): (V3, Option<V3>)| {
            let s = s.map_or(Vec3::ZERO, |s| s.0);
            with(lua, |w| match w.is_flat() {
                true => w.push2(t.0, v.0.truncate(), s.z),
                false => w.impulse(t.0, v.0, s),
            })
        });
        m.add_method("collider", |lua, t, on: bool| {
            attempt(lua, |w| match w.is_flat() {
                true => Ok(w.body_on(t.0, on)),
                false => w.collider(t.0, on).map_err(err),
            })
        });
        m.add_method("attach", |lua, t, (p, bone, off, rot): (Ent, Option<String>, Option<V3>, Option<V3>)| {
            let (off, rot) = (off.map_or(Vec3::ZERO, |o| o.0), rot.map_or(Vec3::ZERO, |r| r.0));
            attempt(lua, |w| w.hang_on(t.0, p.0, bone.as_deref(), off, rot).map_err(err))
        });
        m.add_method("paint", |lua, t, p: BTreeMap<String, String>| {
            attempt(lua, |w| {
                w.garage.iter_mut().for_each(|g| g.repainted(t.0));
                w.repaint(t.0, p).map_err(err)
            })
        });
        super::shade::thing(m);
        lamp::methods(m);
        m.add_method("detach", |lua, t, ()| with(lua, |w| w.let_go(t.0)));
        flat_thing::methods(m);
        flat_puppet::methods(m);
        character::methods(m);
        if FLAT {
            return absent::thing(m);
        }
        super::mist::methods(m);
        super::decals::wiper(m);
        super::water::boat(m);
        physics::methods(m);
        super::fire::methods(m);
        mind::methods(m);
        super::motion::methods(m);
        super::act::methods(m);
        super::strain::methods(m);
        traverse::methods(m);
        beast::methods(m);
        super::car::methods(m);
        super::held::methods(m);
        super::flight::methods(m);
    }
}
fn smooth_pos(e: &Entity) -> Vec3 {
    e.pos + e.char.as_ref().map_or(e.slip2().extend(0.0), |c| c.slip + Vec3::Y * c.stance.ease)
}
fn power(e: &Entity) -> f32 {
    e.light.as_ref().map_or(0.0, |l| l.strength())
}
fn channels(e: &Entity) -> Vec<u8> {
    (1..=8).filter(|k| e.channels >> (k - 1) & 1 == 1).collect()
}
fn fire(e: &Entity) -> f32 {
    e.fire.as_ref().map_or(0.0, |f| f.power)
}
fn lean(e: &Entity) -> V3 {
    e.fire.as_ref().map_or(V3(Vec3::ZERO), |f| V3(Vec3::new(f.lean[0], 0.0, f.lean[1])))
}
fn tint(e: &Entity) -> V3 {
    V3(e.fire.as_ref().map_or(Vec3::ONE, |f| f.tint.into()))
}
pub(super) fn yaw(w: &World, id: u32) -> f32 {
    let figure = w.get(id).and_then(|e| e.char.as_ref()).map(|c| c.yaw);
    figure.unwrap_or_else(|| object::yaw_of(w.place_now(id).rot))
}
pub(super) fn set_yaw(w: &mut World, id: u32, v: f32) {
    match w.get_mut(id).and_then(|e| e.char.as_mut()) {
        Some(c) => c.yaw = v,
        None => w.change_place(id, |p| p.rot = object::turned(p.rot, v)),
    }
}
fn teleport(e: &mut Entity, to: Vec3, yaw: Option<f32>) {
    e.pos = to;
    e.prev = e.xform();
    if let Some(m) = e.body2.as_mut().and_then(|b| b.mover.as_mut()) {
        (m.vel, m.ground) = (Default::default(), false);
    }
    if let Some(c) = &mut e.char {
        (c.vel, c.want, c.vy, c.grounded) = (Vec3::ZERO, Vec3::ZERO, 0.0, true);
        c.yaw = yaw.unwrap_or(c.yaw);
        c.stance = Stance { rope: to, last: to, ..Default::default() };
        c.unhand(false);
        if let Some(t) = &mut c.travel {
            t.moved_away();
        }
        if c.mount.is_some_and(|m| m.chair.is_some()) {
            (c.mount, c.anim.saddle) = (None, None);
        }
        c.anim.reset();
    }
}
