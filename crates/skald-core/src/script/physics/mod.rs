//! Gelenke, Seile, Räume, Stoffe, Druckwellen und Fragen an die Physik: `world:joint{…}`, `world:overlap{…}`.
mod body;
mod cloth;
mod rays;
mod slide;
mod things;

pub(super) use body::{fields, methods};

use super::{
    R,
    access::{V3, attempt, with},
    entity::{Ent, handle},
    error::{bad, err},
};
use crate::{
    phys::{Hit, Sight, is_thing},
    scene::{ChainDesc, ColliderDesc, JointDesc, VehicleDesc, VolumeDesc, quat_deg},
    world::Blast,
};
use glam::Vec3;
use mlua::{Lua, LuaSerdeExt, Table, UserDataMethods, Value};
use serde::Deserialize;
pub(super) use things::VehicleU;
use things::{JointU, VolumeU};

/// Frage nach allem, was eine Form berührt, mit `dir` und `max` unterwegs
#[derive(Deserialize)]
#[serde(default, deny_unknown_fields)]
struct Ask {
    shape: String,
    size: Vec<f32>,
    pos: Vec3,
    rot: [f32; 3],
    dir: Vec3,
    max: f32,
    fixed: bool,
    loose: bool,
    limbs: bool,
}
impl Default for Ask {
    fn default() -> Self {
        Self {
            shape: "sphere".into(),
            size: vec![0.5],
            pos: Vec3::ZERO,
            rot: [0.0; 3],
            dir: Vec3::ZERO,
            max: 0.0,
            fixed: true,
            loose: true,
            limbs: false,
        }
    }
}

/// Dinge in einer Tabelle durch ihre Nummern ersetzen, `a_bone` dahinter hängen. Die Tabelle des Skripts bleibt, wie sie ist.
fn ends(lua: &Lua, t: &Table, keys: &[&str]) -> R<Table> {
    let out = lua.create_table()?;
    for p in t.pairs::<Value, Value>() {
        let (k, v) = p?;
        out.raw_set(k, v)?;
    }
    for k in keys {
        let bone_key = format!("{k}_bone");
        let bone: Option<String> = out.get(&bone_key[..])?;
        out.set(&bone_key[..], Value::Nil)?;
        let mut name = match out.get(*k)? {
            Value::UserData(u) => format!("#{}", u.borrow::<Ent>()?.0),
            Value::String(s) => s.to_string_lossy(),
            _ => continue,
        };
        if let Some(b) = bone {
            name += &format!("/{b}");
        }
        out.set(*k, name)?;
    }
    Ok(out)
}
/// Ausnahme `ignore = ding` herausnehmen
fn ignored(t: &Table) -> R<u32> {
    let id = t.get::<Option<Ent>>("ignore")?.map_or(0, |e| e.0);
    t.set("ignore", Value::Nil)?;
    Ok(id)
}
pub(super) fn hit_table(lua: &Lua, h: Hit) -> R<Table> {
    let t = lua.create_table()?;
    (t.set("pos", V3(h.pos))?, t.set("normal", V3(h.normal))?, t.set("dist", h.dist)?);
    // Ein Stamm im Land ist kein Ding, aber eine Pflanze
    if let Some(p) = with(lua, |w| w.scape.as_ref().and_then(|s| s.plant_of(h.entity)))? {
        t.set("plant", p.to_string())?;
    } else if is_thing(h.entity) {
        t.set("entity", handle(lua, h.entity)?)?;
    } else if let Some(id) = with(lua, |w| w.sim.as_ref().and_then(|l| l.house_of(h.entity)))? {
        t.set("building", id)?;
    }
    Ok(t)
}
/// Womit ein Sehstrahl rechnet: `{ ignore = ding, loose = false, soil = false }`
pub(super) fn sight(t: Option<Table>) -> R<(Sight, bool)> {
    let mut s = Sight { limbs: false, ..Default::default() };
    let mut soil = true;
    for p in t.into_iter().flat_map(|t| t.pairs::<String, Value>().collect::<Vec<_>>()) {
        match p? {
            (k, Value::Boolean(b)) if k == "fixed" => s.fixed = b,
            (k, Value::Boolean(b)) if k == "loose" => s.loose = b,
            (k, Value::Boolean(b)) if k == "limbs" => s.limbs = b,
            (k, Value::Boolean(b)) if k == "soil" => soil = b,
            (k, Value::UserData(u)) if k == "ignore" => s.ignore = u.borrow::<Ent>()?.0,
            (k, _) => {
                return bad(format!("world:ray: '{k}' is not an option. Allowed: fixed, loose, limbs, soil, ignore"));
            }
        }
    }
    Ok((s, soil))
}

/// `world:…`
pub(super) fn world<U, M: UserDataMethods<U>>(m: &mut M) {
    m.add_method("joint", |lua, _, t: Value| {
        let id = match t {
            Value::String(n) => with(lua, |w| w.phys.find_joint(&n.to_string_lossy()))?,
            Value::Table(t) => {
                let d: JointDesc = lua.from_value(Value::Table(ends(lua, &t, &["a", "b"])?))?;
                Some(attempt(lua, |w| w.join(&d).map_err(err))?)
            }
            _ => return bad("world:joint needs a table or the name of a joint"),
        };
        id.map(|id| lua.create_userdata(JointU(id))).transpose()
    });
    m.add_method("rope", |lua, _, t: Table| {
        let d: ChainDesc = lua.from_value(Value::Table(ends(lua, &t, &["a", "b"])?))?;
        let ids = attempt(lua, |w| w.rope(&d).map_err(err))?;
        ids.into_iter().map(|i| handle(lua, i)).collect::<R<Vec<_>>>()
    });
    m.add_method("volume", |lua, _, t: Value| {
        let id = match t {
            Value::String(n) => {
                let n = n.to_string_lossy();
                with(lua, |w| w.yard.volumes.iter().find(|v| v.desc.name == n).map(|v| v.id))?
            }
            t => {
                let d: VolumeDesc = lua.from_value(t)?;
                Some(attempt(lua, |w| w.volume(d).map_err(err))?)
            }
        };
        id.map(|id| lua.create_userdata(VolumeU(id))).transpose()
    });
    m.add_method("vehicle", |lua, _, t: Value| {
        let id = match t {
            Value::String(n) => {
                let n = n.to_string_lossy();
                with(lua, |w| w.yard.carts.iter().find(|v| v.desc.name == n || v.desc.body == n).map(|v| v.id))?
            }
            Value::Table(t) => {
                let d: VehicleDesc = lua.from_value(Value::Table(ends(lua, &t, &["body"])?))?;
                Some(attempt(lua, |w| w.vehicle(d).map_err(err))?)
            }
            _ => return bad("world:vehicle needs a table or the name of a vehicle"),
        };
        id.map(|id| lua.create_userdata(VehicleU(id))).transpose()
    });
    m.add_method("cloth", |lua, _, t: Table| cloth::hang(lua, &t));
    // Klinge von a nach b durch Seile und Stoffe. Antwort: so viele Gelenke und Dreiecke sind durchtrennt
    m.add_method("slash", |lua, _, (a, b, r): (V3, V3, Option<f32>)| {
        let r = r.unwrap_or(0.03);
        with(lua, |w| {
            // Weiche Körper sind innen gefüllt, ein Schnitt in die Haut wäre nur ein Loch
            let thin = w.cloths.list.values_mut().filter(|c| !c.weave.desc.solid);
            (w.phys.cut_ropes(a.0, b.0, r), thin.map(|c| c.slash(a.0, b.0, r)).sum::<usize>())
        })
    });
    m.add_method("blast", |lua, _, t: Table| {
        let b: Blast = lua.from_value(Value::Table(t))?;
        with(lua, |w| w.blast(&b))
    });
    m.add_method("gravity", |lua, _, g: Option<V3>| {
        if g.is_some_and(|g| !g.0.is_finite()) {
            return bad("world:gravity needs three numbers, one of them is not a number: look for a division by zero");
        }
        with(lua, |w| {
            w.phys.rules.gravity = g.map_or(w.phys.rules.gravity, |g| g.0);
            V3(w.phys.rules.gravity)
        })
    });
    m.add_method("wind", |lua, _, p: V3| with(lua, |w| V3(w.wind_at(p.0))));
    m.add_method("overlap", |lua, _, t: Table| {
        let t = ends(lua, &t, &[])?;
        let ignore = ignored(&t)?;
        let a: Ask = lua.from_value(Value::Table(t))?;
        let (d, s) = a.split(ignore);
        let mut ids: Vec<u32> = attempt(lua, |w| w.phys.overlap(&d, a.pos, quat_deg(a.rot), &s).map_err(err))?
            .into_iter()
            .map(|t| t.id)
            .collect();
        ids.dedup();
        ids.into_iter().filter(|i| is_thing(*i)).map(|i| handle(lua, i)).collect::<R<Vec<_>>>()
    });
    m.add_method("rays", |lua, _, a: (Value, Vec<V3>, Option<f32>, Option<Table>)| rays::rays(lua, a));
    m.add_method("sweep", |lua, _, t: Table| {
        let t = ends(lua, &t, &[])?;
        let ignore = ignored(&t)?;
        let a: Ask = lua.from_value(Value::Table(t))?;
        if a.dir.length() < 1e-4 || a.max <= 0.0 {
            return bad("world:sweep needs a direction in 'dir' and a distance in 'max'");
        }
        let (d, s) = a.split(ignore);
        let hit = attempt(lua, |w| w.phys.cast(&d, a.pos, quat_deg(a.rot), a.dir.normalize(), a.max, &s).map_err(err))?;
        hit.map(|h| hit_table(lua, h)).transpose()
    });
}
impl Ask {
    fn split(&self, ignore: u32) -> (ColliderDesc, Sight) {
        let d = ColliderDesc { shape: self.shape.clone(), size: self.size.clone(), ..Default::default() };
        (d, Sight { fixed: self.fixed, loose: self.loose, limbs: self.limbs, ignore })
    }
}
