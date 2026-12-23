//! `e:slide(weg, { … })`: ein beliebiges Ding durch die Welt schieben, mit Stufen, Hängen und eigenem „oben“.
use super::super::{
    R,
    access::{V3, attempt, table_or},
    entity::{Ent, handle},
    error::{bad, err},
};
use crate::phys::{Slid, SlideDesc, is_thing};
use mlua::{Lua, Table, UserDataMethods};

fn answer(lua: &Lua, s: &Slid) -> R<Table> {
    let t = lua.create_table()?;
    (t.set("way", V3(s.way))?, t.set("grounded", s.grounded)?, t.set("sliding", s.sliding)?);
    let hits = lua.create_table()?;
    for m in &s.met {
        let h = lua.create_table()?;
        (h.set("pos", V3(m.pos))?, h.set("normal", V3(m.normal))?);
        if is_thing(m.entity) {
            h.set("entity", handle(lua, m.entity)?)?;
        }
        hits.push(h)?;
    }
    t.set("hits", hits)?;
    Ok(t)
}
pub(super) fn methods<M: UserDataMethods<Ent>>(m: &mut M) {
    m.add_method("slide", |lua, t, (way, o): (V3, Option<Table>)| {
        let d: SlideDesc = table_or(lua, o)?;
        let s = attempt(lua, |w| {
            if d.up.length_squared() < 1e-6 {
                return bad("e:slide: up must not be zero");
            }
            w.slide_thing(t.0, way.0, &d).map_err(err)
        })?;
        answer(lua, &s)
    });
}
