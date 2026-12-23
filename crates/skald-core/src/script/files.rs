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
pub const STD: [(&str, &str); 29] = [
    ("skald/creature", include_str!("../../lua/creature.luau")),
    ("skald/crowd", include_str!("../../lua/crowd.luau")),
    ("skald/combat", include_str!("../../lua/combat.luau")),
    ("skald/camera", include_str!("../../lua/camera.luau")),
    ("skald/story", include_str!("../../lua/story.luau")),
    ("skald/logic", include_str!("../../lua/logic.luau")),
    ("skald/subtitles", include_str!("../../lua/subtitles.luau")),
    ("skald/voice", include_str!("../../lua/voice.luau")),
    ("skald/save", include_str!("../../lua/save.luau")),
    ("skald/dialogue", include_str!("../../lua/dialogue.luau")),
    ("skald/dialogue/core", include_str!("../../lua/dialogue/core.luau")),
    ("skald/dialogue/line", include_str!("../../lua/dialogue/line.luau")),
    ("skald/dialogue/steps", include_str!("../../lua/dialogue/steps.luau")),
    ("skald/dialogue/camera", include_str!("../../lua/dialogue/camera.luau")),
    ("skald/dialogue/stage", include_str!("../../lua/dialogue/stage.luau")),
    ("skald/dialogue/choices", include_str!("../../lua/dialogue/choices.luau")),
    ("skald/quests", include_str!("../../lua/quests.luau")),
    ("skald/bag", include_str!("../../lua/bag.luau")),
    ("skald/codex", include_str!("../../lua/codex.luau")),
    ("skald/skills", include_str!("../../lua/skills.luau")),
    ("skald/hud", include_str!("../../lua/hud.luau")),
    ("skald/journal", include_str!("../../lua/journal.luau")),
    ("skald/cutscene", include_str!("../../lua/cutscene.luau")),
    ("skald/cutscene/tracks", include_str!("../../lua/cutscene/tracks.luau")),
    ("skald/cutscene/rigs", include_str!("../../lua/cutscene/rigs.luau")),
    ("skald/motion", include_str!("../../lua/motion.luau")),
    ("skald/ui", include_str!("../../lua/ui.luau")),
    ("skald/ui/layout", include_str!("../../lua/ui/layout.luau")),
    ("skald/ui/focus", include_str!("../../lua/ui/focus.luau")),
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
        let s = fresh(&n, seen).unwrap_or_else(|| s.to_string());
        lua.load(s).set_name(format!("={n}.luau")).eval()?
    } else {
        let p = game.join("scripts").join(format!("{n}.luau"));
        let Ok(s) = files::read_to_string(&p) else {
            return bad(format!(
                "require(\"{n}\"): {} is missing. Included modules: {}",
                p.display(),
                STD.map(|s| s.0).join(", ")
            ));
        };
        seen.borrow_mut().push(p);
        lua.load(s).set_name(format!("=scripts/{n}.luau")).eval()?
    };
    let v = if v.is_nil() { Value::Boolean(true) } else { v };
    loaded.set(n, &v)?;
    Ok(v)
}
/// Für die Arbeit an den Bausteinen selbst: SKALD_LUA nennt den Ordner, aus dem sie statt aus dem Programm kommen
fn fresh(n: &str, seen: &Read) -> Option<String> {
    let p = Path::new(&std::env::var_os("SKALD_LUA")?).join(format!("{}.luau", n.strip_prefix("skald/")?));
    let s = std::fs::read_to_string(&p).ok()?;
    seen.borrow_mut().push(p);
    Some(s)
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
