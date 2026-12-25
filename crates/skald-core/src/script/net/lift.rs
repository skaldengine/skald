//! Eine Welt, die bleibt, überdauert auch neue Fassungen des Spiels: `scripts/migrate.luau` hebt sie an wie jeden
//! Spielstand, dazu unter `people`, was von jedem ihrer Leute bleibt.
use super::super::{
    R,
    error::{bad, clean},
    require::{self, Read},
};
use crate::{assets::Assets, net::Lasting};
use anyhow::Result;
use mlua::{Function, Lua, LuaSerdeExt, Table, Value};
use serde::{Serialize, de::DeserializeOwned};

/// Vor dem ersten Skript, das etwas davon sieht
pub(in crate::script) fn lift_alone(a: &Assets, l: &mut Lasting) -> Result<()> {
    if !l.is_old() {
        return Ok(());
    }
    let lua = Lua::new();
    require::register(&lua, &a.packs, &a.unsaved, &Read::default()).and_then(|_| lift(&lua, l)).map_err(clean)
}
pub(super) fn lift(lua: &Lua, l: &mut Lasting) -> R<()> {
    if !l.is_old() {
        return Ok(());
    }
    let steps: Table = lua.globals().get::<Function>("require")?.call("migrate")?;
    let to = l.edition.0;
    if let (Some(from), Some((_, store))) = (l.version, &mut l.begin) {
        for v in from + 1..=to {
            let Some(f) = steps.get::<Option<Function>>(v)? else {
                return bad(format!("scripts/migrate.luau has no step [{v}] for the world '{}'", l.name));
            };
            *store = step(lua, &f, &*store)?;
        }
    }
    // Wer länger nicht da war, ist vielleicht älter als die Welt
    let people: Option<Table> = steps.get("people")?;
    for p in l.people.old(to) {
        for v in p.version + 1..=to {
            if let Some(f) = people.as_ref().map(|t| t.get::<Option<Function>>(v)).transpose()?.flatten() {
                p.kept = step(lua, &f, &p.kept)?;
            }
        }
        p.version = to;
    }
    Ok(())
}
/// Der Schritt darf die Tabelle ändern oder eine neue zurückgeben
fn step<T: Serialize + DeserializeOwned>(lua: &Lua, f: &Function, old: &T) -> R<T> {
    let t = match lua.to_value(old)? {
        Value::Table(t) => t,
        _ => lua.create_table()?,
    };
    let new: Option<Table> = f.call(&t)?;
    lua.from_value(Value::Table(new.unwrap_or(t)))
}

#[cfg(test)]
mod tests {
    use super::*;
    use serde_json::json;

    #[test]
    fn a_world_and_its_people_are_lifted_step_by_step() {
        let dir = std::env::temp_dir().join(format!("skald_lift_{}", std::process::id()));
        let mut l = Lasting::open(&dir, (3, String::new())).unwrap();
        l.version = Some(1);
        l.begin = Some(("s".into(), json!({ "gold": 1, "list": [1, 2] }).as_object().cloned().unwrap()));
        for (who, version) in [([1; 16], 1), ([2; 16], 2), ([3; 16], 3)] {
            l.people.note(who, |p| (p.kept, p.version) = (json!({ "n": 1 }), version));
        }
        let lua = Lua::new();
        let steps = "function require() return {
            [2] = function(s) s.gold += 1 end,
            [3] = function(s) return { coins = s.gold * 10, list = s.list } end,
            people = { [2] = function(k) k.n += 1 end, [3] = function(k) return { n = k.n * 10 } end },
        } end";
        lua.load(steps).exec().unwrap();
        lift(&lua, &mut l).unwrap();
        let (_, store) = l.begin.clone().unwrap();
        assert_eq!((store["coins"].as_f64(), store["list"].as_array().map(Vec::len)), (Some(20.0), Some(2)));
        let n = |who: u8| l.people.get(&[who; 16]).unwrap().kept["n"].as_f64().unwrap();
        assert_eq!((n(1), n(2), n(3)), (20.0, 10.0, 1.0));
        // Ein Schritt fehlt: lieber gar nicht als halb
        (l.version, l.edition.0) = (Some(3), 4);
        assert!(lift(&lua, &mut l).unwrap_err().to_string().contains("no step [4]"));
        drop(l);
        let _ = std::fs::remove_dir_all(&dir);
    }
}
