//! Dateien für Skripte: `require` für andere Skripte und die mitgelieferten Bausteine, `data` für Tabellen aus TOML.
use super::{R, error::bad};
use crate::files;
use mlua::{Lua, LuaSerdeExt, Table, Value};
use std::{
    cell::RefCell,
    path::{Path, PathBuf},
    rc::Rc,
};

/// Alle gelesenen Dateien, damit der Dev-Modus sie beobachten kann
pub(super) type Read = Rc<RefCell<Vec<PathBuf>>>;

/// Mitgelieferte Bausteine, erreichbar mit `require("skald/…")`
pub const STD: [(&str, &str); 14] = [
    ("skald/creature", include_str!("../../lua/creature.luau")),
    ("skald/crowd", include_str!("../../lua/crowd.luau")),
    ("skald/combat", include_str!("../../lua/combat.luau")),
    ("skald/camera", include_str!("../../lua/camera.luau")),
    ("skald/story", include_str!("../../lua/story.luau")),
    ("skald/menu", include_str!("../../lua/menu.luau")),
    ("skald/glyphs", include_str!("../../lua/glyphs.luau")),
    ("skald/menu/base", include_str!("../../lua/menu/base.luau")),
    ("skald/menu/words", include_str!("../../lua/menu/words.luau")),
    ("skald/menu/dialog", include_str!("../../lua/menu/dialog.luau")),
    ("skald/menu/row", include_str!("../../lua/menu/row.luau")),
    ("skald/menu/detail", include_str!("../../lua/menu/detail.luau")),
    ("skald/menu/page", include_str!("../../lua/menu/page.luau")),
    ("skald/menu/keys", include_str!("../../lua/menu/keys.luau")),
];

/// `game` ist der Ordner des Spiels.
pub(super) fn register(lua: &Lua, game: &Path, seen: &Read) -> R<()> {
    let (g, loaded) = (lua.globals(), lua.create_table()?);
    let (dir, read) = (game.to_path_buf(), seen.clone());
    g.set("require", lua.create_function(move |lua, n: String| require(lua, n, &loaded, &dir, &read))?)?;
    let (dir, read) = (game.to_path_buf(), seen.clone());
    g.set("data", lua.create_function(move |lua, n: String| data(lua, &n, &dir, &read))?)
}
/// Dateien aus scripts/ und mitgelieferte Bausteine, jede nur einmal
fn require(lua: &Lua, n: String, loaded: &Table, game: &Path, seen: &Read) -> R<Value> {
    let have: Value = loaded.get(n.as_str())?;
    if !have.is_nil() {
        return Ok(have);
    }
    let v: Value = if let Some((_, s)) = STD.iter().find(|(k, _)| *k == n) {
        lua.load(*s).set_name(format!("={n}.luau")).eval()?
    } else {
        let p = game.join("scripts").join(format!("{n}.luau"));
        let Ok(s) = files::read_to_string(&p) else {
            return bad(format!(
                "require(\"{n}\"): {} is missing. Included modules: {}",
                p.display(),
                STD.map(|s| s.0).iter().filter(|n| !n.contains("menu/")).copied().collect::<Vec<_>>().join(", ")
            ));
        };
        seen.borrow_mut().push(p);
        lua.load(s).set_name(format!("=scripts/{n}.luau")).eval()?
    };
    let v = if v.is_nil() { Value::Boolean(true) } else { v };
    loaded.set(n, &v)?;
    Ok(v)
}
/// Tabellen aus toml-Dateien des Spiels, z. B. Dialoge
fn data(lua: &Lua, n: &str, game: &Path, seen: &Read) -> R<Value> {
    let p = game.join(format!("{n}.toml"));
    let Ok(s) = files::read_to_string(&p) else {
        return bad(format!("data(\"{n}\"): {} is missing", p.display()));
    };
    seen.borrow_mut().push(p);
    let t: toml::Table = toml::from_str(&s).map_err(|e| mlua::Error::runtime(format!("{n}.toml: {e}")))?;
    lua.to_value(&t)
}
