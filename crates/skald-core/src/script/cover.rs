//! `nav:cover`: Plätze, die vor jemandem schützen, aus dem, was in der Szene steht.
use super::{
    R,
    access::{V3, attempt, with},
    entity::Ent,
    error::bad,
    nav::mesh,
};
use crate::ai::{Guard, Hide};
use glam::Vec3;
use mlua::{Lua, Table, Value};

const KEYS: [&str; 7] = ["from", "against", "radius", "near", "apart", "shoot", "count"];

/// `None`: Diesen Gegner gibt es nicht mehr
fn place(lua: &Lua, v: &Value) -> R<Option<Vec3>> {
    match v {
        Value::UserData(u) => {
            let id = u.borrow::<Ent>()?.0;
            with(lua, |w| w.get(id).map(|e| e.pos))
        }
        Value::Vector(v) => Ok(Some(Vec3::new(v.x(), v.y(), v.z()))),
        _ => bad("nav:cover: `against` needs a place, an entity, or a list of them"),
    }
}
/// Ohne Tabelle wird nur nachgesehen, wo überhaupt Deckung ist
pub(super) fn cover(lua: &Lua, t: Option<Table>) -> R<Vec<Table>> {
    let Some(t) = t else {
        attempt(lua, |w| {
            mesh(w, |n, w| {
                n.find_covers(w);
                Ok(())
            })
        })?;
        return Ok(vec![]);
    };
    for p in t.clone().pairs::<String, Value>() {
        let k = p?.0;
        if !KEYS.contains(&&k[..]) {
            return bad(format!("nav:cover: there is no option '{k}'. Available: {}", KEYS.join(", ")));
        }
    }
    let Some(from) = t.get::<Option<V3>>("from")? else {
        return bad("nav:cover needs `from`, the place of whoever looks for cover");
    };
    let foes: Vec<Option<Vec3>> = match t.get::<Value>("against")? {
        Value::Nil => return bad("nav:cover needs `against`, whom it has to protect from"),
        Value::Table(l) => l.sequence_values::<Value>().map(|v| place(lua, &v?)).collect::<R<_>>()?,
        v => vec![place(lua, &v)?],
    };
    let apart: Vec<V3> = t.get::<Option<_>>("apart")?.unwrap_or_default();
    let q = Guard {
        from: from.0,
        foes: foes.into_iter().flatten().collect(),
        radius: t.get::<Option<f32>>("radius")?.unwrap_or(14.0).clamp(1.0, 60.0),
        near: t.get::<Option<f32>>("near")?.unwrap_or(4.0),
        apart: apart.into_iter().map(|p| p.0).collect(),
        shoot: t.get::<Option<bool>>("shoot")?.unwrap_or(false),
        most: t.get::<Option<usize>>("count")?.unwrap_or(1),
    };
    let found = attempt(lua, |w| {
        // Ohne Netz gibt es die übliche Meldung
        mesh(w, |_, _| Ok(()))?;
        let mut ai = std::mem::take(&mut w.ai);
        let r = ai.hide(w, &q);
        w.ai = ai;
        Ok(r)
    })?;
    let one = |h: Hide| {
        let (r, c) = (lua.create_table()?, h.cover);
        (r.set("pos", V3(c.at))?, r.set("dir", V3(c.dir))?, r.set("score", h.score)?);
        (r.set("low", c.low)?, r.set("left", c.lean[0])?, r.set("right", c.lean[1])?);
        Ok(r)
    };
    found.into_iter().map(one).collect()
}
