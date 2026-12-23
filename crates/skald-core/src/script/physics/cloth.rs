//! Stoffe: `world:cloth{…}`, `tuch:pin{…}`, `tuch:unpin("seil")`, `tuch:slash(a, b)`.
use super::super::{
    R,
    access::{V3, attempt, with},
    entity::{Ent, handle},
    error::{bad, err},
};
use crate::{scene::ClothDesc, soft::PinDesc, world::World};
use mlua::{Lua, LuaSerdeExt, Table, UserDataMethods, Value};

pub(super) fn hang(lua: &Lua, t: &Table) -> R<Value> {
    let t = super::ends(lua, t, &[])?;
    if let Some(pins) = t.get::<Option<Vec<Table>>>("pin")? {
        let pins: Vec<Table> = pins.iter().map(|p| super::ends(lua, p, &["to"])).collect::<R<_>>()?;
        t.set("pin", pins)?;
    }
    let d: ClothDesc = lua.from_value(Value::Table(t))?;
    let id = attempt(lua, |w| w.hang(&d).map_err(err))?;
    handle(lua, id)
}
fn known(w: &World, id: u32) -> R<()> {
    let what = w.get(id).map_or("this thing", |e| if e.name.is_empty() { &e.model } else { &e.name });
    if w.cloths.list.contains_key(&id) { Ok(()) } else { bad(format!("'{what}' is not a cloth")) }
}

pub(super) fn methods<M: UserDataMethods<Ent>>(m: &mut M) {
    m.add_method("pin", |lua, t, d: Table| {
        let d: PinDesc = lua.from_value(Value::Table(super::ends(lua, &d, &["to"])?))?;
        attempt(lua, |w| {
            known(w, t.0)?;
            w.sew(t.0, &d).map_err(err)
        })
    });
    // Ohne Namen löst sich alles. Antwort: so viele Punkte sind jetzt frei
    m.add_method("unpin", |lua, t, name: Option<String>| {
        attempt(lua, |w| {
            known(w, t.0)?;
            Ok(w.cloths.list.get_mut(&t.0).map_or(0, |c| c.unpin_named(name.as_deref())))
        })
    });
    // Schnitt von a nach b. Antwort: so viele Dreiecke sind durchtrennt
    m.add_method("slash", |lua, t, (a, b, r): (V3, V3, Option<f32>)| {
        with(lua, |w| w.cloths.list.get_mut(&t.0).map_or(0, |c| c.slash(a.0, b.0, r.unwrap_or(0.03))))
    });
}
