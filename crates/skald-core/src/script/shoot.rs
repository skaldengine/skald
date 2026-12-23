//! `world:shoot`: was ein Schuss der Reihe nach trifft.
use super::{
    R,
    access::{V3, with},
    entity::{Ent, handle},
    error::bad,
    world::WorldU,
};
use crate::{
    phys::is_thing,
    world::{Shot, Struck},
};
use mlua::{Lua, Table, UserDataMethods, Value};

const KEYS: [&str; 8] = ["from", "dir", "range", "by", "skip", "width", "pierce", "bodies"];

/// Anfrage lesen. Von Hand statt mit serde, weil Dinge darin stehen und es in jedem Schuss geschieht
fn read(t: &Table) -> R<Shot> {
    for p in t.pairs::<String, Value>() {
        let k = p?.0;
        if !KEYS.contains(&k.as_str()) {
            return bad(format!("world:shoot: unknown key '{k}'. Allowed: {}", KEYS.join(", ")));
        }
    }
    let (Some(from), Some(dir), Some(range)) =
        (t.get::<Option<V3>>("from")?, t.get::<Option<V3>>("dir")?, t.get::<Option<f32>>("range")?)
    else {
        return bad("world:shoot needs from, dir and range: world:shoot{ from = eye, dir = d, range = 90 }");
    };
    let Some(dir) = dir.0.try_normalize() else { return bad("world:shoot: dir has no length") };
    let mut skip: Vec<u32> = t.get::<Option<Vec<Ent>>>("skip")?.unwrap_or_default().iter().map(|e| e.0).collect();
    skip.extend(t.get::<Option<Ent>>("by")?.map(|e| e.0));
    Ok(Shot {
        from: from.0,
        dir,
        range,
        skip,
        width: t.get::<Option<f32>>("width")?.unwrap_or(0.0),
        pierce: t.get::<Option<f32>>("pierce")?.unwrap_or(0.0),
        bodies: t.get::<Option<u32>>("bodies")?.unwrap_or(1),
    })
}
fn table(lua: &Lua, h: Struck) -> R<Table> {
    let t = lua.create_table()?;
    t.raw_set("pos", V3(h.pos))?;
    t.raw_set("normal", V3(h.normal))?;
    t.raw_set("dist", h.dist)?;
    t.raw_set("surface", h.surface)?;
    t.raw_set("left", h.left)?;
    t.raw_set("depth", h.depth)?;
    t.raw_set("zone", h.zone)?;
    t.raw_set("out", h.out.map(V3))?;
    if is_thing(h.entity) {
        t.raw_set("entity", handle(lua, h.entity)?)?;
    }
    Ok(t)
}
pub(super) fn methods<M: UserDataMethods<WorldU>>(m: &mut M) {
    m.add_method("shoot", |lua, _, t: Table| {
        let s = read(&t)?;
        let hits = with(lua, |w| w.shoot(&s))?;
        hits.into_iter().map(|h| table(lua, h)).collect::<R<Vec<_>>>()
    });
}
