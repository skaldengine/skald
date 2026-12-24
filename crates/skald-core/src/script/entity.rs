//! Was ein Skript mit einem Ding machen kann: `e.pos`, `e.glow`, `e:attach(…)`. Figuren können mehr, siehe `character`.
use super::{
    R,
    access::{V3, attempt, with},
    beast, character,
    error::{bad, err},
    flat_puppet, flat_thing, lamp, mind, physics, traverse,
};
use crate::{
    scene::{LightDesc, bits, quat_deg},
    world::{Attach, AttachTo, Entity, Stance, World},
};
use glam::{EulerRot, Mat4, Quat, Vec3};
use mlua::{FromLua, IntoLua, Lua, LuaSerdeExt, Table, UserData, UserDataFields, UserDataMethods, Value};
use std::collections::BTreeMap;

/// Baut die Handles, damit dasselbe Ding in Luau immer derselbe Wert ist.
struct Handles(Table);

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
    lua.set_app_data(Handles(lua.create_table()?));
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
    Ok(Value::UserData(u))
}

/// Feld nur zum Lesen. Entfernte Dinge kommen als `None` an.
pub(super) fn info<F: UserDataFields<Ent>, T: IntoLua + 'static>(
    f: &mut F,
    name: &'static str,
    get: fn(Option<&Entity>) -> T,
) {
    f.add_field_method_get(name, move |lua, t| with(lua, |w| get(w.get(t.0))));
}
/// Feld zum Lesen und Schreiben. Bei entfernten Dingen ein Fehler.
pub(super) fn field<F: UserDataFields<Ent>, T: FromLua + IntoLua + 'static>(
    f: &mut F,
    name: &'static str,
    get: impl Fn(&mut Entity) -> R<T> + 'static,
    set: impl Fn(&mut Entity, T) -> R<()> + 'static,
) {
    f.add_field_method_get(name, move |lua, t| {
        attempt(lua, |w| match w.get_mut(t.0) {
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
/// Wie `field`, für Werte, die jedes Ding hat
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
        value(f, "name", |e| e.name.clone(), |e, v| e.name = v);
        value(f, "pos", |e| V3(e.pos), |e, v| e.pos = v.0);
        // Ort ohne die Rucke von Stufen, für Kameras
        info(f, "smooth_pos", |e| V3(e.map_or(Vec3::ZERO, smooth_pos)));
        value(f, "scale", |e| e.scale.x, |e, v| e.scale = Vec3::splat(v));
        value(f, "visible", |e| e.visible, |e, v| e.visible = v);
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
        value(f, "yaw", yaw, set_yaw);
        value(f, "power", power, |e, v| e.light.get_or_insert_with(LightDesc::default).power = Some(v));
        value(f, "channels", channels, |e, v| e.channels = bits(&v));
        value(f, "mark", |e| e.mark as f32, |e, v: f32| e.mark = v.clamp(0.0, 255.0) as u8);
        value(f, "fire", fire, |e, v| e.fire.get_or_insert_with(Default::default).power = v);
        value(f, "fire_tint", tint, |e, v| e.fire.get_or_insert_with(Default::default).tint = v.0.into());
        flat_thing::fields(f);
        character::fields(f);
        physics::fields(f);
        super::fire::fields(f);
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
        m.add_method("remove", |lua, t, ()| with(lua, |w| w.remove(t.0)));
        // Drehung in Grad: drehen, neigen, rollen
        m.add_method("rotate", |lua, t, (y, x, z): (f32, Option<f32>, Option<f32>)| {
            let rot = quat_deg([y, x.unwrap_or(0.0), z.unwrap_or(0.0)]);
            edit(lua, t, |e| e.rot = rot)
        });
        m.add_method("teleport", |lua, t, (p, yaw): (V3, Option<f32>)| edit(lua, t, |e| teleport(e, p.0, yaw)));
        // Losen Körper anstoßen: Geschwindigkeit, Drehung
        m.add_method("push", |lua, t, (v, s): (V3, Option<V3>)| {
            let s = s.map_or(Vec3::ZERO, |s| s.0);
            with(lua, |w| match w.is_flat() {
                true => w.push2(t.0, v.0.truncate(), s.z),
                false => w.phys.impulse(t.0, v.0, s),
            })
        });
        m.add_method("collider", |lua, t, on: bool| {
            attempt(lua, |w| match w.is_flat() {
                true => Ok(w.body_on(t.0, on)),
                false => w.collider(t.0, on).map_err(err),
            })
        });
        // An ein anderes Ding hängen: Knochen oder "hand"
        m.add_method("attach", |lua, t, (p, bone, off, rot): (Ent, Option<String>, Option<V3>, Option<V3>)| {
            let (off, rot) = (off.map_or(Vec3::ZERO, |o| o.0), rot.map_or(Vec3::ZERO, |r| r.0));
            attempt(lua, |w| attach(w, t.0, p.0, bone.as_deref(), off, rot))
        });
        // Materialien tauschen, eine leere Tabelle gibt die alten zurück
        m.add_method("paint", |lua, t, p: BTreeMap<String, String>| attempt(lua, |w| w.repaint(t.0, p).map_err(err)));
        super::shade::thing(m);
        lamp::methods(m);
        super::decals::wiper(m);
        m.add_method("detach", |lua, t, ()| edit(lua, t, |e| e.attach = None));
        super::water::boat(m);
        flat_thing::methods(m);
        flat_puppet::methods(m);
        character::methods(m);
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
/// Etwas am Ding ändern. Gibt es das Ding nicht mehr, passiert nichts.
fn edit(lua: &Lua, t: &Ent, f: impl FnOnce(&mut Entity)) -> R<()> {
    with(lua, |w| w.get_mut(t.0).map_or((), f))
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
    e.fire.map_or(0.0, |f| f.power)
}
fn tint(e: &Entity) -> V3 {
    V3(e.fire.map_or(Vec3::ONE, |f| f.tint.into()))
}
fn yaw(e: &Entity) -> f32 {
    e.char.as_ref().map_or_else(|| e.rot.to_euler(EulerRot::YXZ).0.to_degrees(), |c| c.yaw)
}
fn set_yaw(e: &mut Entity, v: f32) {
    if let Some(c) = &mut e.char {
        c.yaw = v;
    } else {
        let r = e.rot.to_euler(EulerRot::YXZ);
        e.rot = Quat::from_euler(EulerRot::YXZ, v.to_radians(), r.1, r.2);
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
        // Wer hing oder fiel, tut es am neuen Ort nicht mehr
        c.unhand(false);
        if let Some(t) = &mut c.travel {
            t.moved_away();
        }
        // Aus einem Fahrzeug heraus. Ein Reiter bleibt auf seinem Tier
        if c.mount.is_some_and(|m| m.chair.is_some()) {
            (c.mount, c.anim.saddle) = (None, None);
        }
        c.anim.reset();
    }
}
/// `item` an `parent` hängen, mit Versatz und Drehung in Grad
fn attach(w: &mut World, item: u32, parent: u32, bone: Option<&str>, off: Vec3, rot: Vec3) -> R<()> {
    if item == parent {
        return bad("e:attach: an entity cannot hang on itself, name another one");
    }
    let to = match bone {
        Some("weapon") => {
            w.wield(parent, item);
            return Ok(());
        }
        None => AttachTo::Root,
        Some("hand") => AttachTo::Hand(1),
        Some("hand_links") => AttachTo::Hand(0),
        Some(b) => match w.get(parent).and_then(|e| e.char.as_ref()).and_then(|c| c.anim.rig.bone(b)) {
            Some(i) => AttachTo::Bone(i),
            None => return bad(format!("there is no bone '{b}'")),
        },
    };
    if let Some(e) = w.get_mut(item) {
        let local = Mat4::from_scale_rotation_translation(e.scale, quat_deg(rot.into()), off);
        e.attach = Some(Attach { parent, to, local });
    }
    Ok(())
}
