//! Ereignisse aus der Physik als Tabellen: `touch`, `enter`, `leave`, `break`, `collapse`, `crack`, `rip`, `snap`, `bump`, `drop`,
//! `fall`, `rest`, `rise`.
use super::{R, access::V3, entity::handle};
use crate::{phys::is_thing, world::Stir};
use mlua::{Lua, Table};

pub(super) fn describe(lua: &Lua, s: Stir) -> R<(&'static str, Table)> {
    let t = lua.create_table()?;
    // Gelände, Pflanzen, Häuser einer Simulation und Druckwellen sind kein Ding, dort bleibt das Feld leer
    let put = |k: &str, id: u32| if is_thing(id) { t.set(k, handle(lua, id)?) } else { Ok(()) };
    let kind = match s {
        Stir::Touch { a, b, bodies, kinds: [ma, mb], pos, normal, speed, impulse } => {
            (put("a_body", bodies[0])?, put("b_body", bodies[1])?);
            (put("a", a)?, put("b", b)?, t.set("a_material", ma)?, t.set("b_material", mb)?);
            (t.set("pos", V3(pos))?, t.set("normal", V3(normal))?);
            (t.set("speed", speed)?, t.set("impulse", impulse)?);
            "touch"
        }
        Stir::Volume { name, who, here } => {
            (put("who", who)?, t.set("name", name)?);
            if here { "enter" } else { "leave" }
        }
        Stir::Snap { name, id, pos } => {
            (t.set("name", name)?, t.set("id", id)?, t.set("pos", V3(pos))?);
            "snap"
        }
        Stir::Bump { who, by, pos, dir, speed, impulse } => {
            (put("who", who)?, put("by", by)?, t.set("pos", V3(pos))?, t.set("dir", V3(dir))?);
            (t.set("speed", speed)?, t.set("impulse", impulse)?);
            "bump"
        }
        Stir::Break { who, pos, area, left } => {
            put("who", who)?;
            t.set("pos", V3(pos))?;
            t.set("area", area)?;
            t.set("left", left)?;
            "break"
        }
        Stir::Collapse { who, pos, mass, left } => {
            put("who", who)?;
            (t.set("pos", V3(pos))?, t.set("mass", mass)?, t.set("left", left)?);
            "collapse"
        }
        Stir::Crack { who, pos, area } => {
            put("who", who)?;
            t.set("pos", V3(pos))?;
            t.set("area", area)?;
            "crack"
        }
        Stir::Rip { who, pos } => {
            put("who", who)?;
            t.set("pos", V3(pos))?;
            "rip"
        }
        Stir::Fall { who } => {
            put("who", who)?;
            "fall"
        }
        Stir::Rest { who } => {
            put("who", who)?;
            "rest"
        }
        Stir::Rise { who } => {
            put("who", who)?;
            "rise"
        }
        Stir::Drop { who, item } => {
            (put("who", who)?, put("item", item)?);
            "drop"
        }
    };
    Ok((kind, t))
}
