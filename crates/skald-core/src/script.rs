//! Luau-Schnittstelle: Was Skripte sehen und tun können. Komplette Liste in docs/en/scripting.md.
use crate::{
    anim::EventDesc,
    assets::Assets,
    fx::{BoltDesc, FxDesc, KINDS, RingDesc, TrailDesc},
    input::{ACTIONS, Input, Replay},
    scene::{EntityDesc, LightDesc, SceneDesc, quat_deg},
    ui::Text,
    world::{Attach, AttachTo, AudioCmd, Event, Look, World},
};
use anyhow::{Context, Result};
use glam::{EulerRot, Mat4, Quat, Vec3};
use mlua::{
    FromLua, Function, IntoLua, Lua, LuaSerdeExt, MultiValue, Table, UserData, UserDataFields, UserDataMethods, Value,
    Vector, VmState,
};
use serde::Deserialize;
use skald_render::Stamp;
use std::{
    cell::{Cell, RefCell, RefMut},
    path::PathBuf,
    rc::Rc,
    time::{Duration, Instant},
};

type Shared = Rc<RefCell<World>>;
type R<T> = mlua::Result<T>;
/// Baut die Handles, damit dasselbe Ding in Luau immer derselbe Wert ist.
struct Handles(Table);

#[derive(Clone, Copy)]
pub struct V3(pub Vec3);
impl FromLua for V3 {
    fn from_lua(v: Value, lua: &Lua) -> R<Self> {
        Vector::from_lua(v, lua).map(|v| V3(Vec3::new(v.x(), v.y(), v.z())))
    }
}
impl IntoLua for V3 {
    fn into_lua(self, lua: &Lua) -> R<Value> {
        Vector::new(self.0.x, self.0.y, self.0.z).into_lua(lua)
    }
}
fn bad<T>(m: impl std::fmt::Display) -> R<T> {
    Err(mlua::Error::runtime(m.to_string()))
}
fn err(e: anyhow::Error) -> mlua::Error {
    mlua::Error::runtime(format!("{e:#}"))
}
fn world(lua: &Lua) -> R<Shared> {
    lua.app_data_ref::<Shared>().map(|w| w.clone()).ok_or_else(|| mlua::Error::runtime("there is no world"))
}
macro_rules! w {
    ($lua:expr, $n:ident) => {
        let shared = world($lua)?;
        #[allow(unused_mut)]
        let mut $n: RefMut<World> = shared.borrow_mut();
    };
}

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
fn handle(lua: &Lua, id: u32) -> R<Value> {
    let t = lua.app_data_ref::<Handles>().unwrap().0.clone();
    let v: Value = t.raw_get(id)?;
    if !v.is_nil() {
        return Ok(v);
    }
    let u = lua.create_userdata(Ent(id))?;
    t.raw_set(id, &u)?;
    Ok(Value::UserData(u))
}

fn table_or<T: for<'a> Deserialize<'a> + Default>(lua: &Lua, t: Option<Table>) -> R<T> {
    t.map_or_else(|| Ok(T::default()), |t| lua.from_value(Value::Table(t)))
}

#[derive(Deserialize, Default)]
#[serde(default, deny_unknown_fields)]
struct PlayOpts {
    fade: Option<f32>,
    speed: Option<f32>,
    start: f32,
    /// Am Ende stehen bleiben
    hold: bool,
}
#[derive(Deserialize, Default)]
#[serde(default, deny_unknown_fields)]
struct SoundOpts {
    pos: Option<Vec3>,
    vol: Option<f32>,
    pitch: Option<f32>,
    /// Hörweite in Metern
    range: Option<f32>,
}
#[derive(Deserialize, Default)]
#[serde(default, deny_unknown_fields)]
struct AttackOpts {
    radius: Option<f32>,
    bone: Option<String>,
}
#[derive(Deserialize, Default)]
#[serde(default, deny_unknown_fields)]
struct TextOpts {
    size: Option<f32>,
    color: Option<[f32; 4]>,
    align: f32,
    spacing: f32,
    shadow: Option<f32>,
}
impl TextOpts {
    fn text(&self) -> Text {
        let d = Text::default();
        Text {
            size: self.size.unwrap_or(d.size),
            color: self.color.unwrap_or(d.color),
            align: self.align,
            spacing: self.spacing,
            shadow: self.shadow.unwrap_or(d.shadow),
        }
    }
}
#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
struct StampOpts {
    pos: Vec3,
    #[serde(default)]
    dir: Option<Vec3>,
    len: f32,
    width: f32,
    depth: f32,
    #[serde(default)]
    pack: f32,
}

macro_rules! field {
    ($f:ident, $n:literal, $t:ty, |$e:ident| $get:expr, |$e2:ident, $v:ident| $set:expr) => {
        $f.add_field_method_get($n, |lua, this| {
            w!(lua, w);
            let Some($e) = w.get_mut(this.0) else {
                return bad(concat!("'", $n, "' cannot be read: the entity no longer exists"));
            };
            Ok($get)
        });
        $f.add_field_method_set($n, |lua, this, $v: $t| {
            w!(lua, w);
            let Some($e2) = w.get_mut(this.0) else {
                return bad(concat!("'", $n, "' cannot be set: the entity no longer exists"));
            };
            $set;
            Ok(())
        });
    };
}
macro_rules! char {
    ($e:expr) => {
        match $e.char.as_mut() {
            Some(c) => c,
            None => return bad(format!("'{}' is not a character", $e.name)),
        }
    };
}
impl UserData for Ent {
    fn add_fields<F: UserDataFields<Self>>(f: &mut F) {
        f.add_field_method_get("id", |_, t| Ok(t.0));
        f.add_field_method_get("alive", |lua, t| {
            w!(lua, w);
            Ok(w.get(t.0).is_some())
        });
        f.add_field_method_get("model", |lua, t| {
            w!(lua, w);
            Ok(w.get(t.0).map(|e| e.model.clone()).unwrap_or_default())
        });
        f.add_field_method_set("model", |lua, t, v: String| {
            w!(lua, w);
            w.set_model(t.0, &v).map_err(mlua::Error::external)
        });
        f.add_field_method_get("tags", |lua, t| {
            w!(lua, w);
            Ok(w.get(t.0).map(|e| e.tags.clone()).unwrap_or_default())
        });
        f.add_field_method_get("grounded", |lua, t| {
            w!(lua, w);
            Ok(w.get(t.0).and_then(|e| e.char.as_ref()).is_none_or(|c| c.grounded))
        });
        // Aktuelle Animation: Name, Zeit, Länge
        f.add_field_method_get("clip", |lua, t| {
            w!(lua, w);
            Ok(w.get(t.0).and_then(|e| e.char.as_ref()).and_then(|c| c.anim.current().map(|x| x.0.to_string())))
        });
        f.add_field_method_get("clip_time", |lua, t| {
            w!(lua, w);
            Ok(w.get(t.0).and_then(|e| e.char.as_ref()).and_then(|c| c.anim.current().map(|x| x.1)).unwrap_or(0.0))
        });
        f.add_field_method_get("forward", |lua, t| {
            w!(lua, w);
            Ok(V3(w.get(t.0).map_or(Vec3::NEG_Z, |e| e.rot * Vec3::NEG_Z)))
        });
        f.add_field_method_get("right", |lua, t| {
            w!(lua, w);
            Ok(V3(w.get(t.0).map_or(Vec3::X, |e| e.rot * Vec3::X)))
        });
        field!(f, "name", String, |e| e.name.clone(), |e, v| e.name = v);
        field!(f, "pos", V3, |e| V3(e.pos), |e, v| e.pos = v.0);
        field!(f, "scale", f32, |e| e.scale.x, |e, v| e.scale = Vec3::splat(v));
        field!(f, "visible", bool, |e| e.visible, |e, v| e.visible = v);
        field!(f, "glow", f32, |e| e.glow, |e, v| e.glow = v);
        field!(f, "snow", f32, |e| e.snow, |e, v| e.snow = v);
        field!(f, "dissolve", f32, |e| e.dissolve, |e, v| e.dissolve = v);
        field!(f, "tint", [f32; 4], |e| e.tint, |e, v| e.tint = v);
        field!(
            f,
            "yaw",
            f32,
            |e| e.char.as_ref().map_or_else(|| e.rot.to_euler(EulerRot::YXZ).0.to_degrees(), |c| c.yaw),
            |e, v| {
                if let Some(c) = &mut e.char {
                    c.yaw = v;
                } else {
                    let r = e.rot.to_euler(EulerRot::YXZ);
                    e.rot = Quat::from_euler(EulerRot::YXZ, v.to_radians(), r.1, r.2);
                }
            }
        );
        field!(f, "power", f32, |e| e.light.map_or(0.0, |l| l.power), |e, v| e
            .light
            .get_or_insert_with(LightDesc::default)
            .power = v);
        field!(f, "fire", f32, |e| e.fire.map_or(0.0, |l| l.power), |e, v| e
            .fire
            .get_or_insert_with(Default::default)
            .power = v);
        field!(f, "fire_tint", V3, |e| V3(e.fire.map_or(Vec3::ONE, |l| l.tint.into())), |e, v| e
            .fire
            .get_or_insert_with(Default::default)
            .tint = v.0.into());
        // Figuren
        field!(f, "vel", V3, |e| V3(char!(e).vel), |e, v| char!(e).want = v.0);
        field!(f, "jump", f32, |e| char!(e).vy, |e, v| {
            let c = char!(e);
            (c.vy, c.grounded) = (v, false);
        });
        field!(f, "solid", bool, |e| char!(e).solid, |e, v| char!(e).solid = v);
        field!(f, "hurtable", bool, |e| char!(e).hurtable, |e, v| char!(e).hurtable = v);
        field!(f, "frozen", bool, |e| char!(e).frozen, |e, v| char!(e).frozen = v);
        field!(f, "root_scale", f32, |e| char!(e).root_scale, |e, v| char!(e).root_scale = v);
        field!(f, "clip_speed", f32, |e| char!(e).anim.speed(), |e, v| char!(e).anim.set_speed(v));
    }
    fn add_methods<M: UserDataMethods<Self>>(m: &mut M) {
        m.add_meta_method("__tostring", |lua, t, ()| {
            w!(lua, w);
            Ok(w.get(t.0).map_or("(removed)".into(), |e| {
                format!("{}#{}", if e.name.is_empty() { &e.model } else { &e.name }, t.0)
            }))
        });
        m.add_method("remove", |lua, t, ()| {
            w!(lua, w);
            w.remove(t.0);
            Ok(())
        });
        // Drehung in Grad: drehen, neigen, rollen
        m.add_method("rotate", |lua, t, (y, x, z): (f32, Option<f32>, Option<f32>)| {
            w!(lua, w);
            if let Some(e) = w.get_mut(t.0) {
                e.rot = quat_deg([y, x.unwrap_or(0.0), z.unwrap_or(0.0)]);
            }
            Ok(())
        });
        m.add_method("teleport", |lua, t, (p, yaw): (V3, Option<f32>)| {
            w!(lua, w);
            if let Some(e) = w.get_mut(t.0) {
                e.pos = p.0;
                e.prev = e.xform();
                if let Some(c) = &mut e.char {
                    (c.vel, c.want, c.vy, c.grounded) = (Vec3::ZERO, Vec3::ZERO, 0.0, true);
                    c.yaw = yaw.unwrap_or(c.yaw);
                    c.anim.reset();
                }
            }
            Ok(())
        });
        // Losen Körper anstoßen: Geschwindigkeit, Drehung
        m.add_method("push", |lua, t, (v, s): (V3, Option<V3>)| {
            w!(lua, w);
            w.phys.impulse(t.0, v.0, s.map_or(Vec3::ZERO, |s| s.0));
            Ok(())
        });
        m.add_method("collider", |lua, t, on: bool| {
            w!(lua, w);
            w.collider(t.0, on).map_err(err)
        });
        // An ein anderes Ding hängen: Knochen oder "hand"
        m.add_method("attach", |lua, t, (p, bone, off, rot): (Ent, Option<String>, Option<V3>, Option<V3>)| {
            w!(lua, w);
            if bone.as_deref() == Some("weapon") {
                w.wield(p.0, t.0);
                return Ok(());
            }
            let to = match bone.as_deref() {
                None => AttachTo::Root,
                Some("hand") => AttachTo::Hand(1),
                Some("hand_links") => AttachTo::Hand(0),
                Some(b) => match w.get(p.0).and_then(|e| e.char.as_ref()).and_then(|c| c.anim.rig.bone(b)) {
                    Some(i) => AttachTo::Bone(i),
                    None => return bad(format!("there is no bone '{b}'")),
                },
            };
            let r = rot.map_or(Vec3::ZERO, |r| r.0);
            if let Some(e) = w.get_mut(t.0) {
                e.attach = Some(Attach {
                    parent: p.0,
                    to,
                    local: Mat4::from_scale_rotation_translation(
                        e.scale,
                        quat_deg(r.into()),
                        off.map_or(Vec3::ZERO, |o| o.0),
                    ),
                });
            }
            Ok(())
        });
        m.add_method("detach", |lua, t, ()| {
            w!(lua, w);
            if let Some(e) = w.get_mut(t.0) {
                e.attach = None;
            }
            Ok(())
        });
        // ---- Figuren
        m.add_method("play", |lua, t, (n, o): (String, Option<Table>)| {
            let o: PlayOpts = table_or(lua, o)?;
            w!(lua, w);
            let c = w.clip(t.0, &n).map_err(err)?;
            let len = c.len;
            let sp = o.speed.unwrap_or(1.0);
            let e = w.get_mut(t.0).unwrap();
            char!(e).anim.play(c, o.fade.unwrap_or(0.14), sp, o.start, o.hold);
            Ok((len - o.start) / sp.max(0.01))
        });
        m.add_method("stop", |lua, t, fade: Option<f32>| {
            w!(lua, w);
            let Some(e) = w.get_mut(t.0) else { return Ok(()) };
            char!(e).anim.stop(fade.unwrap_or(0.2));
            Ok(())
        });
        m.add_method("base", |lua, t, n: String| {
            w!(lua, w);
            let c = w.clip(t.0, &n).map_err(err)?;
            let e = w.get_mut(t.0).unwrap();
            char!(e).anim.set_base(c);
            Ok(())
        });
        m.add_method("events", |lua, t, n: String| {
            w!(lua, w);
            let c = w.clip(t.0, &n).map_err(err)?;
            let out = lua.create_table()?;
            for EventDesc { t, name, value } in &c.events {
                let r = lua.create_table()?;
                (r.set("t", *t)?, r.set("name", name.as_str())?, r.set("value", *value)?);
                out.push(r)?;
            }
            Ok(out)
        });
        m.add_method("look", |lua, t, at: Value| {
            let l = match &at {
                Value::Nil => Look::None,
                Value::UserData(u) => Look::Entity(u.borrow::<Ent>()?.0),
                v => Look::At(V3::from_lua(v.clone(), lua)?.0),
            };
            w!(lua, w);
            let Some(e) = w.get_mut(t.0) else { return Ok(()) };
            char!(e).look = l;
            Ok(())
        });
        m.add_method("flinch", |lua, t, d: V3| {
            w!(lua, w);
            let Some(e) = w.get_mut(t.0) else { return Ok(()) };
            char!(e).anim.flinch(d.0);
            Ok(())
        });
        m.add_method("body", |lua, t, (pts, ups): (Vec<V3>, Option<Vec<V3>>)| {
            w!(lua, w);
            let Some(e) = w.get_mut(t.0) else { return Ok(()) };
            let c = char!(e);
            if c.anim.rig.free.is_none() {
                return bad("e:body needs a character with `body = \"…\"` in characters/");
            }
            if pts.len() < 2 {
                return bad("e:body needs at least two points, from neck to tail");
            }
            c.anim.line.at = pts.into_iter().map(|p| p.0).collect();
            c.anim.line.up = ups.unwrap_or_default().into_iter().map(|p| p.0).collect();
            Ok(())
        });
        m.add_method("turn", |lua, t, (n, a, b, r): (String, f32, Option<f32>, Option<f32>)| {
            w!(lua, w);
            let Some(e) = w.get_mut(t.0) else { return Ok(()) };
            let c = char!(e);
            let Some(k) = c.anim.rig.bone(&n) else { return bad(format!("there is no bone '{n}'")) };
            c.anim.line.turn.insert(k, crate::scene::quat_deg([a, b.unwrap_or(0.0), r.unwrap_or(0.0)]));
            Ok(())
        });
        m.add_method("bone", |lua, t, n: String| {
            w!(lua, w);
            let Some(e) = w.get_mut(t.0) else { return bad("the character no longer exists") };
            match char!(e).anim.bone_pos(&n) {
                Some(p) => Ok(V3(p)),
                None => bad(format!("there is no bone '{n}'")),
            }
        });
        m.add_method("blade", |lua, t, ()| {
            w!(lua, w);
            Ok(w.blade(t.0).map_or((None, None), |(a, b)| (Some(V3(a)), Some(V3(b)))))
        });
        // Schaden an: gibt eine Nummer zurück, die im hit-Ereignis wiederkommt
        m.add_method("attack", |lua, t, o: Option<Table>| {
            let o: AttackOpts = table_or(lua, o)?;
            w!(lua, w);
            w.start_attack(t.0, o.radius, o.bone.as_deref()).map_err(err)
        });
        m.add_method("attack_end", |lua, t, ()| {
            w!(lua, w);
            if let Some(c) = w.get_mut(t.0).and_then(|e| e.char.as_mut()) {
                c.attack = None;
            }
            Ok(())
        });
    }
}

/// Einzelne Werte der Szenenstimmung: `world.env.fog = 0.02`
struct EnvU;
impl UserData for EnvU {
    fn add_methods<M: UserDataMethods<Self>>(m: &mut M) {
        m.add_meta_method("__index", |lua, _, k: String| {
            w!(lua, w);
            let j = serde_json::to_value(&w.scene.env).map_err(mlua::Error::external)?;
            match j.get(&k) {
                Some(v) => lua.to_value(v),
                None => bad(format!(
                    "world.env.{k} does not exist. Available: {}",
                    j.as_object().unwrap().keys().cloned().collect::<Vec<_>>().join(", ")
                )),
            }
        });
        m.add_meta_method("__newindex", |lua, _, (k, v): (String, Value)| {
            let v: serde_json::Value = lua.from_value(v)?;
            w!(lua, w);
            w.set_env(&k, v).map_err(err)
        });
    }
}
impl World {
    pub fn set_env(&mut self, k: &str, v: serde_json::Value) -> Result<()> {
        let mut j = serde_json::to_value(&self.scene.env)?;
        let o = j.as_object_mut().unwrap();
        anyhow::ensure!(
            o.contains_key(k),
            "env.{k} does not exist. Available: {}",
            o.keys().cloned().collect::<Vec<_>>().join(", ")
        );
        o.insert(k.into(), v);
        self.scene.env = serde_json::from_value(j).with_context(|| format!("env.{k}"))?;
        Ok(())
    }
}

struct WorldU;
impl UserData for WorldU {
    fn add_fields<F: UserDataFields<Self>>(f: &mut F) {
        f.add_field_method_get("env", |lua, _| lua.create_userdata(EnvU));
        f.add_field_method_get("scene", |lua, _| {
            w!(lua, w);
            Ok(w.scene_name.clone())
        });
        f.add_field_method_get("fire_power", |lua, _| {
            w!(lua, w);
            Ok(w.scene.fire.map_or(0.0, |f| f.power))
        });
        f.add_field_method_set("fire_power", |lua, _, v: f32| {
            w!(lua, w);
            if let Some(f) = &mut w.scene.fire {
                f.power = v;
            }
            Ok(())
        });
        // 0 = schwarz, 1 = normal
        f.add_field_method_get("fade", |lua, _| {
            w!(lua, w);
            Ok(w.fade)
        });
        f.add_field_method_set("fade", |lua, _, v: f32| {
            w!(lua, w);
            w.fade = v.clamp(0.0, 1.0);
            Ok(())
        });
    }
    fn add_methods<M: UserDataMethods<Self>>(m: &mut M) {
        m.add_method("find", |lua, _, n: String| {
            let id = {
                w!(lua, w);
                w.find(&n)
            };
            id.map_or(Ok(Value::Nil), |i| handle(lua, i))
        });
        m.add_method("all", |lua, _, tag: Option<String>| {
            let ids: Vec<u32> = {
                w!(lua, w);
                w.entities
                    .iter()
                    .filter(|e| tag.as_ref().is_none_or(|t| e.tags.contains(t) || e.model == *t))
                    .map(|e| e.id)
                    .collect()
            };
            ids.into_iter().map(|i| handle(lua, i)).collect::<R<Vec<_>>>()
        });
        m.add_method("spawn", |lua, _, t: Table| {
            let d: EntityDesc = lua.from_value(Value::Table(t))?;
            let id = {
                w!(lua, w);
                w.spawn(&d).map_err(err)?
            };
            handle(lua, id)
        });
        m.add_method("ground", |lua, _, (x, z): (f32, f32)| {
            w!(lua, w);
            Ok(w.ground(x, z))
        });
        m.add_method("water", |lua, _, (x, z): (f32, f32)| {
            let v = {
                w!(lua, w);
                w.water.at(x, z).map(|p| (p, w.ground(x, z)))
            };
            v.map(|(p, g)| {
                let t = lua.create_table()?;
                t.set("y", p.y)?;
                t.set("depth", (p.y - g).max(0.0))?;
                t.set("flow", V3(Vec3::new(p.x, 0.0, p.z)))?;
                Ok::<_, mlua::Error>(t)
            })
            .transpose()
        });
        m.add_method("ripple", |lua, _, (at, size, power): (V3, Option<f32>, Option<f32>)| {
            w!(lua, w);
            w.drops.push([at.0.x, at.0.z, size.unwrap_or(0.3), -0.05 * power.unwrap_or(1.0)]);
            Ok(())
        });
        m.add_method("ray", |lua, _, (from, dir, max): (V3, V3, f32)| {
            let (hit, h) = {
                w!(lua, w);
                let h = w.height.clone();
                (w.phys.ray(from.0, dir.0, max, h.as_deref()), h.is_some())
            };
            let _ = h;
            hit.map(|h| {
                let t = lua.create_table()?;
                t.set("pos", V3(h.pos))?;
                t.set("normal", V3(h.normal))?;
                t.set("dist", h.dist)?;
                if h.entity != 0 {
                    t.set("entity", handle(lua, h.entity)?)?;
                }
                Ok(t)
            })
            .transpose()
        });
        m.add_method("load", |lua, _, s: String| {
            w!(lua, w);
            w.goto = Some(s);
            Ok(())
        });
        m.add_method("quit", |lua, _, ()| {
            w!(lua, w);
            w.quit = true;
            Ok(())
        });
        m.add_method("random", |lua, _, (a, b): (f32, f32)| {
            w!(lua, w);
            Ok(w.rng.range(a, b))
        });
    }
}

struct CamU;
impl UserData for CamU {
    fn add_fields<F: UserDataFields<Self>>(f: &mut F) {
        macro_rules! cam {
            ($n:literal, $t:ty, |$c:ident| $g:expr, |$d:ident, $v:ident| $s:expr) => {
                f.add_field_method_get($n, |lua, _| {
                    w!(lua, w);
                    let $c = &w.cam;
                    Ok($g)
                });
                f.add_field_method_set($n, |lua, _, $v: $t| {
                    w!(lua, w);
                    let $d = &mut w.cam;
                    $s;
                    Ok(())
                });
            };
        }
        cam!("pos", V3, |c| V3(c.pos), |c, v| c.pos = v.0);
        cam!("target", V3, |c| V3(c.target), |c, v| c.target = v.0);
        cam!("fov", f32, |c| c.fov, |c, v| c.fov = v);
        cam!("roll", f32, |c| c.roll, |c, v| c.roll = v);
        cam!("focus", f32, |c| c.focus, |c, v| c.focus = v);
        cam!("aperture", f32, |c| c.aperture, |c, v| c.aperture = v);
        cam!("see_through", f32, |c| c.see_through, |c, v| c.see_through = v);
    }
    fn add_methods<M: UserDataMethods<Self>>(m: &mut M) {
        m.add_method("cut", |lua, _, ()| {
            w!(lua, w);
            w.cut = true;
            Ok(())
        });
        m.add_method("shake", |lua, _, a: f32| {
            w!(lua, w);
            w.shake(a);
            Ok(())
        });
    }
}

struct InputU;
impl InputU {
    fn bit(n: &str) -> R<u16> {
        Input::action(n)
            .ok_or_else(|| mlua::Error::runtime(format!("Unknown action '{n}'. Available: {}", ACTIONS.join(", "))))
    }
}
impl UserData for InputU {
    fn add_fields<F: UserDataFields<Self>>(f: &mut F) {
        macro_rules! get { ($($n:literal => |$i:ident| $e:expr),*) => { $(f.add_field_method_get($n, |lua, _| { w!(lua, w); let $i = &w.input; Ok($e) });)* } }
        get!("x" => |i| i.mv.x, "y" => |i| i.mv.y, "look_x" => |i| i.look.x, "look_y" => |i| i.look.y, "pad" => |i| i.pad);
    }
    fn add_methods<M: UserDataMethods<Self>>(m: &mut M) {
        m.add_method("pressed", |lua, _, n: String| {
            let b = Self::bit(&n)?;
            w!(lua, w);
            Ok(w.pressed(b))
        });
        m.add_method("down", |lua, _, n: String| {
            let b = Self::bit(&n)?;
            w!(lua, w);
            Ok(w.input.down & b != 0)
        });
        // Taste verbrauchen: danach meldet pressed() in diesem Bild nichts mehr
        m.add_method("consume", |lua, _, n: String| {
            let b = Self::bit(&n)?;
            w!(lua, w);
            w.last_down |= b;
            Ok(())
        });
    }
}

struct TimeU;
impl UserData for TimeU {
    fn add_fields<F: UserDataFields<Self>>(f: &mut F) {
        f.add_field_method_get("now", |lua, _| {
            w!(lua, w);
            Ok(w.time)
        });
        f.add_field_method_get("dt", |lua, _| {
            w!(lua, w);
            Ok(w.dt)
        });
        f.add_field_method_get("real_dt", |lua, _| {
            w!(lua, w);
            Ok(w.input.dt.min(0.05))
        });
        f.add_field_method_get("scale", |lua, _| {
            w!(lua, w);
            Ok(w.time_scale)
        });
        f.add_field_method_set("scale", |lua, _, v: f32| {
            w!(lua, w);
            w.time_scale = v.clamp(0.0, 4.0);
            Ok(())
        });
    }
    fn add_methods<M: UserDataMethods<Self>>(m: &mut M) {
        m.add_method("hitstop", |lua, _, s: f32| {
            w!(lua, w);
            w.hitstop = w.hitstop.max(s);
            Ok(())
        });
    }
}

struct AudioU;
impl UserData for AudioU {
    fn add_methods<M: UserDataMethods<Self>>(m: &mut M) {
        m.add_method("play", |lua, _, (name, o): (String, Option<Table>)| {
            let o: SoundOpts = table_or(lua, o)?;
            w!(lua, w);
            w.audio.push(AudioCmd::Play {
                name,
                pos: o.pos,
                vol: o.vol.unwrap_or(1.0),
                pitch: o.pitch.unwrap_or(1.0),
                range: o.range.unwrap_or(30.0),
            });
            Ok(())
        });
        m.add_method("loop", |lua, _, (key, name, vol, fade, o): (String, String, f32, Option<f32>, Option<Table>)| {
            let o: SoundOpts = table_or(lua, o)?;
            w!(lua, w);
            w.audio.push(AudioCmd::Loop {
                key,
                name,
                vol,
                fade: fade.unwrap_or(1.0),
                pos: o.pos,
                range: o.range.unwrap_or(20.0),
            });
            Ok(())
        });
        m.add_method("stop_all", |lua, _, fade: Option<f32>| {
            w!(lua, w);
            w.audio.push(AudioCmd::StopAll { fade: fade.unwrap_or(1.0) });
            Ok(())
        });
    }
}

struct UiU;
impl UserData for UiU {
    fn add_fields<F: UserDataFields<Self>>(f: &mut F) {
        // Bildbreite bei 1080 Zeilen Höhe
        f.add_field_method_get("width", |lua, _| {
            w!(lua, w);
            Ok(w.ui.width)
        });
    }
    fn add_methods<M: UserDataMethods<Self>>(m: &mut M) {
        m.add_method("text", |lua, _, (x, y, s, o): (f32, f32, String, Option<Table>)| {
            let o: TextOpts = table_or(lua, o)?;
            w!(lua, w);
            Ok(w.ui.text(x, y, &s, o.text()))
        });
        m.add_method("measure", |lua, _, (s, size, sp): (String, f32, Option<f32>)| {
            w!(lua, w);
            Ok(w.ui.font.width(&s, size, sp.unwrap_or(0.0)))
        });
        m.add_method("wrap", |lua, _, (s, size, max): (String, f32, f32)| {
            w!(lua, w);
            Ok(w.ui.font.wrap(&s, size, max))
        });
        m.add_method(
            "rect",
            |lua, _, (x, y, ww, h, c, r, soft): (f32, f32, f32, f32, [f32; 4], Option<f32>, Option<f32>)| {
                w!(lua, w);
                w.ui.rect(x, y, ww, h, c, r.unwrap_or(0.0), soft.unwrap_or(0.0));
                Ok(())
            },
        );
        m.add_method(
            "gradient",
            |lua, _, (x, y, ww, h, a, b, down): (f32, f32, f32, f32, [f32; 4], [f32; 4], Option<bool>)| {
                w!(lua, w);
                w.ui.gradient(x, y, ww, h, a, b, down.unwrap_or(true));
                Ok(())
            },
        );
        m.add_method("ring", |lua, _, (x, y, r, th, fill, c): (f32, f32, f32, f32, f32, [f32; 4])| {
            w!(lua, w);
            w.ui.ring(x, y, r, th, fill, c);
            Ok(())
        });
        // Weltpunkt auf den Bildschirm: x, y, sichtbar
        m.add_method("project", |lua, _, p: V3| {
            w!(lua, w);
            let c = w.cam;
            let q = glam::Mat4::look_at_rh(c.pos, c.target, Vec3::Y).transform_point3(p.0);
            let k = 540.0 / (c.fov.to_radians() * 0.5).tan() / (-q.z).max(0.01);
            Ok((w.ui.width * 0.5 + q.x * k, 540.0 - q.y * k, q.z < -0.1))
        });
    }
}

struct FxU;
impl UserData for FxU {
    fn add_methods<M: UserDataMethods<Self>>(m: &mut M) {
        fn desc(lua: &Lua, t: Table) -> R<FxDesc> {
            let d: FxDesc = lua.from_value(Value::Table(t))?;
            if !KINDS.contains(&d.kind.as_str()) {
                return bad(format!("Unknown fx kind '{}'. Allowed: {}", d.kind, KINDS.join(", ")));
            }
            Ok(d)
        }
        m.add_method("burst", |lua, _, t: Table| {
            let d = desc(lua, t)?;
            w!(lua, w);
            w.fx.burst(&d, d.count);
            Ok(())
        });
        m.add_method("emitter", |lua, _, (t, follow): (Table, Option<Ent>)| {
            let d = desc(lua, t)?;
            w!(lua, w);
            let id = w.new_id();
            w.fx.emitter(id, d, follow.map(|f| f.0));
            Ok(id)
        });
        m.add_method("rate", |lua, _, (id, r): (u32, f32)| {
            w!(lua, w);
            if let Some(e) = w.fx.emitters.iter_mut().find(|e| e.id == id) {
                e.desc.rate = r;
            }
            Ok(())
        });
        m.add_method("stop", |lua, _, id: u32| {
            w!(lua, w);
            w.fx.stop(id);
            Ok(())
        });
        // Leuchtende Spur hinter einer Klinge
        m.add_method("trail", |lua, _, t: Table| {
            let who: Ent = t.get("who")?;
            t.set("who", Value::Nil)?;
            let d: TrailDesc = lua.from_value(Value::Table(t.clone()))?;
            t.set("who", who)?;
            w!(lua, w);
            let id = w.new_id();
            w.fx.trail(id, who.0, d);
            Ok(id)
        });
        // Blitz zwischen zwei Punkten
        m.add_method("bolt", |lua, _, t: Table| {
            let d: BoltDesc = lua.from_value(Value::Table(t))?;
            w!(lua, w);
            w.fx.bolt(d);
            Ok(())
        });
        // Leuchtender Ring am Boden, from == to: Warnkreis
        m.add_method("ring", |lua, _, t: Table| {
            let d: RingDesc = lua.from_value(Value::Table(t))?;
            w!(lua, w);
            w.fx.ring(d);
            Ok(())
        });
        // Abdruck im Schnee
        m.add_method("stamp", |lua, _, t: Table| {
            let s: StampOpts = lua.from_value(Value::Table(t))?;
            let d = s.dir.unwrap_or(Vec3::X);
            let d = glam::Vec2::new(d.x, d.z).normalize_or(glam::Vec2::X);
            w!(lua, w);
            w.stamps.push(Stamp {
                pos: [s.pos.x, s.pos.z],
                dir: d.into(),
                len: s.len,
                width: s.width,
                depth: s.depth,
                pack: s.pack,
            });
            Ok(())
        });
    }
}

struct StoreU;
impl UserData for StoreU {
    fn add_methods<M: UserDataMethods<Self>>(m: &mut M) {
        m.add_meta_method("__index", |lua, _, k: String| {
            w!(lua, w);
            w.store.get(&k).map_or(Ok(Value::Nil), |v| lua.to_value(v))
        });
        m.add_meta_method("__newindex", |lua, _, (k, v): (String, Value)| {
            let v: serde_json::Value = lua.from_value(v)?;
            w!(lua, w);
            if v.is_null() {
                w.store.remove(&k);
            } else {
                w.store.insert(k, v);
            }
            w.store_dirty = true;
            Ok(())
        });
    }
}

const PRELUDE: &str = include_str!("../lua/prelude.luau");
/// Mitgelieferte Bausteine, erreichbar mit `require("skald/…")`
pub const STD: [(&str, &str); 5] = [
    ("skald/creature", include_str!("../lua/creature.luau")),
    ("skald/crowd", include_str!("../lua/crowd.luau")),
    ("skald/combat", include_str!("../lua/combat.luau")),
    ("skald/camera", include_str!("../lua/camera.luau")),
    ("skald/story", include_str!("../lua/story.luau")),
];

pub struct Script {
    pub lua: Lua,
    clock: Rc<Cell<Instant>>,
    tick: Option<Function>,
    draw: Option<Function>,
    dispatch: Function,
    advance: Function,
    bot: Option<Function>,
    pub files: Rc<RefCell<Vec<PathBuf>>>,
}

impl Script {
    pub fn new(a: &Assets, w: &Shared, file: &str) -> Result<Self> {
        Self::build(a, w, file).map_err(clean)
    }
    fn build(a: &Assets, w: &Shared, file: &str) -> R<Self> {
        let lua = Lua::new();
        lua.set_app_data(w.clone());
        lua.set_app_data(Handles(lua.create_table()?));
        let g = lua.globals();
        macro_rules! glob { ($($n:literal: $u:expr),*) => { $(g.set($n, $u)?;)* } }
        glob!("world": WorldU, "cam": CamU, "input": InputU, "time": TimeU, "audio": AudioU, "ui": UiU, "fx": FxU, "store": StoreU);
        let sh = w.clone();
        g.set(
            "print",
            lua.create_function(move |lua, v: MultiValue| {
                let t = lua.globals().get::<Function>("tostring")?;
                let s = v.into_iter().map(|v| t.call::<String>(v)).collect::<R<Vec<_>>>()?.join(" ");
                log::info!("[script] {s}");
                let mut w = sh.borrow_mut();
                w.log.push(s);
                let n = w.log.len();
                if n > 200 {
                    w.log.drain(..n - 200);
                }
                Ok(())
            })?,
        )?;
        // require: Dateien aus scripts/ und mitgelieferte Bausteine
        let files = Rc::new(RefCell::new(vec![]));
        let loaded = lua.create_table()?;
        let (game, fl) = (a.game.clone(), files.clone());
        g.set(
            "require",
            lua.create_function(move |lua, n: String| {
                let have: Value = loaded.get(n.as_str())?;
                if !have.is_nil() {
                    return Ok(have);
                }
                let v: Value = if let Some((_, s)) = STD.iter().find(|(k, _)| *k == n) {
                    lua.load(*s).set_name(format!("={n}.luau")).eval()?
                } else {
                    let p = game.join("scripts").join(format!("{n}.luau"));
                    let s = std::fs::read_to_string(&p).map_err(|_| {
                        mlua::Error::runtime(format!(
                            "require(\"{n}\"): {} is missing. Included modules: {}",
                            p.display(),
                            STD.map(|s| s.0).join(", ")
                        ))
                    })?;
                    fl.borrow_mut().push(p);
                    lua.load(s).set_name(format!("=scripts/{n}.luau")).eval()?
                };
                let v = if v.is_nil() { Value::Boolean(true) } else { v };
                loaded.set(n, &v)?;
                Ok(v)
            })?,
        )?;
        // Tabellen aus toml-Dateien des Spiels, z. B. Dialoge
        let game = a.game.clone();
        let fl = files.clone();
        g.set(
            "data",
            lua.create_function(move |lua, n: String| {
                let p = game.join(format!("{n}.toml"));
                let s = std::fs::read_to_string(&p)
                    .map_err(|_| mlua::Error::runtime(format!("data(\"{n}\"): {} is missing", p.display())))?;
                fl.borrow_mut().push(p);
                let t: toml::Table = toml::from_str(&s).map_err(|e| mlua::Error::runtime(format!("{n}.toml: {e}")))?;
                lua.to_value(&t)
            })?,
        )?;
        let clock = Rc::new(Cell::new(Instant::now()));
        let c = clock.clone();
        lua.set_interrupt(move |_| {
            if c.get().elapsed() > Duration::from_secs(3) {
                return Err(mlua::Error::runtime(
                    "the script runs for more than 3 s: probably an endless loop without wait()",
                ));
            }
            Ok(VmState::Continue)
        });
        lua.load(PRELUDE).set_name("=skald/prelude.luau").exec()?;
        let src = a.text(file).map_err(err)?;
        files.borrow_mut().push(a.game.join(file));
        lua.load(src).set_name(format!("={file}")).exec()?;
        let f = |n: &str| g.get::<Option<Function>>(n);
        let s = Self {
            tick: f("tick")?,
            draw: f("draw")?,
            dispatch: g.get("_dispatch")?,
            advance: g.get("_advance")?,
            bot: None,
            clock,
            files,
            lua: lua.clone(),
        };
        if let Some(st) = f("start")? {
            s.clock.set(Instant::now());
            // start() darf wait() benutzen
            g.get::<Function>("go")?.call::<()>(st)?;
        }
        Ok(s)
    }
    pub fn set_bot(&mut self, a: &Assets, name: Option<&str>) -> Result<()> {
        let Some(name) = name else {
            self.bot = None;
            return Ok(());
        };
        let f = format!("bots/{name}.luau");
        let v: Value = self.lua.load(a.text(&f)?).set_name(format!("={f}")).eval().map_err(clean)?;
        self.bot = Some(v.as_function().with_context(|| format!("{f} must return a function"))?.clone());
        Ok(())
    }
    /// Eingabe vom Bot: { x, y, look_x, look_y, attack = true, … }
    pub fn bot_input(&self, dt: f32) -> Result<Option<Input>> {
        self.bot_run(dt).map_err(clean)
    }
    fn bot_run(&self, dt: f32) -> R<Option<Input>> {
        let Some(b) = &self.bot else { return Ok(None) };
        self.clock.set(Instant::now());
        let t: Option<Table> = b.call(dt)?;
        let mut i = Input { dt, pad: true, ..Default::default() };
        if let Some(t) = t {
            let f = |k: &str| t.get::<Option<f32>>(k).map(|v| v.unwrap_or(0.0));
            (i.mv.x, i.mv.y, i.look.x, i.look.y) = (f("x")?, f("y")?, f("look_x")?, f("look_y")?);
            for a in ACTIONS {
                if t.get::<Option<bool>>(a)? == Some(true) {
                    i.set(a);
                }
            }
        }
        Ok(Some(i))
    }
    pub fn tick(&self, w: &Shared) -> Result<()> {
        self.clock.set(Instant::now());
        let (dt, real) = {
            let w = w.borrow();
            (w.dt, w.input.dt.min(0.05))
        };
        self.advance.call::<()>((dt, real)).map_err(clean)?;
        if let Some(t) = &self.tick {
            t.call::<()>(dt).map_err(clean)?;
        }
        Ok(())
    }
    pub fn after(&self, w: &Shared) -> Result<()> {
        self.react(w).map_err(clean)
    }
    fn react(&self, w: &Shared) -> R<()> {
        let ev = std::mem::take(&mut w.borrow_mut().events);
        for e in ev {
            let t = self.lua.create_table()?;
            let h = |id| handle(&self.lua, id);
            let kind = match e {
                Event::Anim { entity, name, value } => {
                    (t.set("who", h(entity)?)?, t.set("name", name)?, t.set("value", value)?);
                    "anim"
                }
                Event::Done { entity, clip } => {
                    (t.set("who", h(entity)?)?, t.set("clip", clip)?);
                    "done"
                }
                Event::Hit { entity, target, key, pos, dir } => {
                    (
                        t.set("who", h(entity)?)?,
                        t.set("target", h(target)?)?,
                        t.set("key", key)?,
                        t.set("pos", V3(pos))?,
                        t.set("dir", V3(dir))?,
                    );
                    "hit"
                }
                Event::Step { entity, pos, force } => {
                    (t.set("who", h(entity)?)?, t.set("pos", V3(pos))?, t.set("force", force)?);
                    "step"
                }
            };
            self.dispatch.call::<()>((kind, t))?;
        }
        if let Some(d) = &self.draw {
            d.call::<()>(())?;
        }
        Ok(())
    }
    /// Beliebigen Luau-Text ausführen, Ergebnis als Text.
    pub fn eval(&self, code: &str) -> Result<String> {
        self.run(code).map_err(clean)
    }
    fn run(&self, code: &str) -> R<String> {
        self.clock.set(Instant::now());
        let v: MultiValue = self.lua.load(code).set_name("=eval").eval()?;
        let show: Function = self.lua.globals().get("_show")?;
        Ok(v.into_iter().map(|v| show.call::<String>(v)).collect::<R<Vec<_>>>()?.join(" "))
    }
}
/// Fehlertext ohne Rust-Innereien: Datei, Zeile, Ursache, Aufrufkette.
fn clean(e: mlua::Error) -> anyhow::Error {
    let s = e.to_string();
    let mut out = vec![];
    for l in s.lines() {
        let l = l.trim().trim_start_matches("runtime error: ").trim_start_matches("syntax error: ");
        if l.is_empty()
            || l == "stack traceback:"
            || l.starts_with("[C]")
            || l.contains("skald/prelude.luau") && out.len() > 1
        {
            continue;
        }
        out.push(l.to_string());
    }
    out.dedup();
    anyhow::anyhow!(out.join("\n  "))
}

/// Nur übersetzen, nicht ausführen: findet Schreibfehler.
pub fn compile(p: &std::path::Path) -> Result<()> {
    let n = p.file_name().unwrap_or_default().to_string_lossy();
    let dir = p.parent().and_then(|d| d.file_name()).unwrap_or_default().to_string_lossy();
    Lua::new()
        .load(std::fs::read_to_string(p)?)
        .set_name(format!("={dir}/{n}"))
        .into_function()
        .map(drop)
        .map_err(clean)
}

/// Ein laufendes Spiel: Welt, Skript und Aufzeichnung.
pub struct Game {
    pub world: Shared,
    pub script: Script,
    pub replay: Replay,
    pub bot: Option<String>,
    /// Letzter Szenenwechsel: Bild, Szene, Spielstand. Von dort beginnt ein Neuaufbau.
    mark: (usize, String, serde_json::Map<String, serde_json::Value>),
}
impl Game {
    pub fn new(a: &Assets, scene: &str, store: serde_json::Map<String, serde_json::Value>) -> Result<Self> {
        Self::start(a, Replay { seed: 7, scene: scene.into(), store, ..Default::default() })
    }
    /// Beginnen, wie es die Aufzeichnung vorgibt. Ihre Bilder kommen aus `run`.
    fn start(a: &Assets, r: Replay) -> Result<Self> {
        let (world, script) = Self::load(a, &r.scene, r.store.clone(), r.seed)?;
        Ok(Self { world, script, mark: (0, r.scene.clone(), r.store.clone()), replay: r, bot: None })
    }
    /// Aufzeichnung abspielen: liefert ein Spiel im Zustand nach `frames` Bildern.
    pub fn play(a: &Assets, r: &Replay, frames: usize) -> Result<Self> {
        let mut g = Self::start(a, Replay { frames: vec![], evals: vec![], ..r.clone() })?;
        g.run(a, r, frames.min(r.frames.len()), Duration::MAX)?;
        Ok(g)
    }
    /// Die Aufzeichnung ab dem jetzigen Bild weiterspielen, bis zum Bild `to`.
    fn run(&mut self, a: &Assets, r: &Replay, to: usize, limit: Duration) -> Result<()> {
        let t = Instant::now();
        self.replay.evals = r.evals.iter().filter(|e| e.0 <= to).cloned().collect();
        for k in self.replay.frames.len()..=to {
            for (_, code) in r.evals.iter().filter(|e| e.0 == k) {
                if let Err(e) = self.script.eval(code) {
                    log::warn!("eval during replay: {e:#}");
                }
            }
            if k == to {
                break;
            }
            self.tick(a, r.frames[k], [1920, 1080]).with_context(|| format!("during replay, frame {k}"))?;
            self.world.borrow_mut().audio.clear();
            anyhow::ensure!(t.elapsed() < limit, "the replay takes longer than {:.0} s", limit.as_secs_f32());
        }
        Ok(())
    }
    fn load(
        a: &Assets,
        scene: &str,
        store: serde_json::Map<String, serde_json::Value>,
        seed: u64,
    ) -> Result<(Shared, Script)> {
        let d = SceneDesc::load(a, scene)?;
        let file = d.script.clone().unwrap_or_else(|| format!("scripts/{scene}.luau"));
        let mut w = World::new(a, scene, d, seed)?;
        w.store = store;
        let w = Rc::new(RefCell::new(w));
        let s = Script::new(a, &w, &file)?;
        Ok((w, s))
    }
    /// Testspieler übernehmen lassen, `None` beendet ihn.
    pub fn set_bot(&mut self, a: &Assets, name: Option<&str>) -> Result<()> {
        self.script.set_bot(a, name)?;
        self.bot = name.map(String::from);
        Ok(())
    }
    /// Luau ausführen und fürs Nachspielen merken.
    pub fn eval(&mut self, code: &str) -> Result<String> {
        let r = self.script.eval(code)?;
        self.replay.evals.push((self.replay.frames.len(), code.into()));
        Ok(r)
    }
    /// Ein Bild weiter. `out` ist die Bildgröße für die Oberfläche.
    pub fn tick(&mut self, a: &Assets, input: Input, out: [u32; 2]) -> Result<()> {
        let input = self.script.bot_input(input.dt)?.unwrap_or(input);
        self.replay.frames.push(input);
        {
            let mut w = self.world.borrow_mut();
            w.begin(input);
            w.ui.begin(out);
        }
        self.script.tick(&self.world)?;
        self.world.borrow_mut().step();
        self.script.after(&self.world)?;
        let next = self.world.borrow_mut().goto.take();
        if let Some(n) = next {
            let store = std::mem::take(&mut self.world.borrow_mut().store);
            (self.world, self.script) =
                Self::load(a, &n, store.clone(), self.replay.seed).with_context(|| format!("scene '{n}'"))?;
            self.mark = (self.replay.frames.len(), n, store);
            self.world.borrow_mut().store_dirty = true;
            self.script.set_bot(a, self.bot.as_deref())?;
        }
        Ok(())
    }
    /// Neu aufbauen und dieselben Eingaben noch einmal durchspielen, bis zum Bild `frames`.
    /// Beginnt beim letzten Szenenwechsel, wenn das Ziel dahinter liegt. `limit`: höchste Rechenzeit.
    pub fn resimulate(&self, a: &Assets, frames: usize, limit: Duration) -> Result<Game> {
        let frames = frames.min(self.replay.frames.len());
        let (from, scene, store) = if frames >= self.mark.0 {
            (self.mark.0, &self.mark.1, &self.mark.2)
        } else {
            (0, &self.replay.scene, &self.replay.store)
        };
        let mut g = Self::start(
            a,
            Replay { seed: self.replay.seed, scene: scene.clone(), store: store.clone(), ..Default::default() },
        )?;
        g.mark.0 = from;
        g.replay = Replay {
            frames: self.replay.frames[..from].to_vec(),
            scene: self.replay.scene.clone(),
            store: self.replay.store.clone(),
            ..g.replay
        };
        // Bots sind Eingaben und stecken schon in der Aufzeichnung, danach spielen sie weiter
        g.run(a, &self.replay, frames, limit)?;
        g.set_bot(a, self.bot.as_deref())?;
        g.world.borrow_mut().cut = true;
        Ok(g)
    }
}
