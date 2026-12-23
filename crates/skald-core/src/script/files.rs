//! Dateien für Skripte: `require` für andere Skripte und die mitgelieferten Bausteine, `data` für Tabellen aus TOML.
use super::{R, code, error::bad};
use crate::files;
use mlua::{Lua, LuaSerdeExt, Table, Value};
use skald_packages::Packages;
use std::{
    cell::RefCell,
    path::{Path, PathBuf},
    rc::Rc,
};

/// Alle gelesenen Dateien, damit der Dev-Modus sie beobachten kann
pub(super) type Read = Rc<RefCell<Vec<PathBuf>>>;

/// Mitgelieferte Bausteine, erreichbar mit `require("skald/…")`
pub const STD: [(&str, &str); 52] = [
    ("skald/creature", include_str!("../../lua/creature.luau")),
    ("skald/crowd", include_str!("../../lua/crowd.luau")),
    ("skald/combat", include_str!("../../lua/combat.luau")),
    ("skald/camera", include_str!("../../lua/camera.luau")),
    ("skald/traverse", include_str!("../../lua/traverse.luau")),
    ("skald/traverse/spray", include_str!("../../lua/traverse/spray.luau")),
    ("skald/beast", include_str!("../../lua/beast.luau")),
    ("skald/pack", include_str!("../../lua/pack.luau")),
    ("skald/story", include_str!("../../lua/story.luau")),
    ("skald/ai", include_str!("../../lua/ai/init.luau")),
    ("skald/ai/mind", include_str!("../../lua/ai/mind.luau")),
    ("skald/ai/squad", include_str!("../../lua/ai/squad.luau")),
    ("skald/ai/spots", include_str!("../../lua/ai/spots.luau")),
    ("skald/ai/shot", include_str!("../../lua/ai/shot.luau")),
    ("skald/ai/duty", include_str!("../../lua/ai/duty.luau")),
    ("skald/ai/fight", include_str!("../../lua/ai/fight.luau")),
    ("skald/ai/parts", include_str!("../../lua/ai/parts.luau")),
    ("skald/ai/kinds", include_str!("../../lua/ai/kinds.luau")),
    ("skald/menu", include_str!("../../lua/menu.luau")),
    ("skald/glyphs", include_str!("../../lua/glyphs.luau")),
    ("skald/menu/base", include_str!("../../lua/menu/base.luau")),
    ("skald/menu/words", include_str!("../../lua/menu/words.luau")),
    ("skald/menu/dialog", include_str!("../../lua/menu/dialog.luau")),
    ("skald/menu/row", include_str!("../../lua/menu/row.luau")),
    ("skald/menu/detail", include_str!("../../lua/menu/detail.luau")),
    ("skald/menu/page", include_str!("../../lua/menu/page.luau")),
    ("skald/menu/keys", include_str!("../../lua/menu/keys.luau")),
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
    ("skald/net", include_str!("../../lua/net.luau")),
    ("skald/ui", include_str!("../../lua/ui.luau")),
    ("skald/ui/layout", include_str!("../../lua/ui/layout.luau")),
    ("skald/ui/focus", include_str!("../../lua/ui/focus.luau")),
];

/// Alle mitgelieferten Bausteine
pub fn all_std() -> impl Iterator<Item = &'static (&'static str, &'static str)> {
    STD.iter().chain(super::kit::KIT)
}

/// Was `require` schon geladen hat
struct Loaded(Table);
pub(super) fn loaded(lua: &Lua) -> Option<Table> {
    lua.app_data_ref::<Loaded>().map(|l| l.0.clone())
}
/// `packs` ist das Spiel mit seinen Paketen.
pub(super) fn register(lua: &Lua, packs: &Packages, seen: &Read) -> R<()> {
    let (g, loaded) = (lua.globals(), lua.create_table()?);
    lua.set_app_data(Loaded(loaded.clone()));
    let (dir, read) = (packs.clone(), seen.clone());
    g.set("require", lua.create_function(move |lua, n: String| require(lua, n, &loaded, &dir, &read))?)?;
    let (dir, read) = (packs.clone(), seen.clone());
    g.set("data", lua.create_function(move |lua, n: String| data(lua, &n, &dir, &read))?)
}
/// Dateien aus scripts/ und mitgelieferte Bausteine, jede nur einmal
fn require(lua: &Lua, n: String, loaded: &Table, packs: &Packages, seen: &Read) -> R<Value> {
    let have: Value = loaded.get(n.as_str())?;
    if !have.is_nil() {
        return Ok(have);
    }
    let v: Value = if let Some((_, s)) = all_std().find(|(k, _)| *k == n) {
        let own = fresh(&n, seen);
        code::chunk(lua, &format!("{n}.luau"), own.as_deref().unwrap_or(s)).eval()?
    } else {
        let p = found(packs, &n);
        let Ok(s) = code::read(&p) else {
            return bad(format!(
                "require(\"{n}\"): {} is missing. Included modules: {}",
                p.display(),
                all_std().map(|s| s.0).filter(|n| n.matches('/').count() == 1).collect::<Vec<_>>().join(", ")
            ));
        };
        seen.borrow_mut().push(p);
        code::chunk(lua, &code::module(&n), &s).eval()?
    };
    let v = if v.is_nil() { Value::Boolean(true) } else { v };
    loaded.set(n, &v)?;
    Ok(v)
}
/// Ein Skript des Spiels, eines Pakets (`lanterns/night`) oder ein Bauteil aus dessen Ordner `parts`
fn found(packs: &Packages, n: &str) -> PathBuf {
    let p = packs.path(&code::module(n));
    if files::exists(&p) {
        return p;
    }
    let part = n.split_once("/parts/").and_then(|(name, part)| {
        let dir = &packs.list.iter().find(|p| p.info.name == name)?.dir;
        Some(dir.join(format!("parts/{part}.luau"))).filter(|p| files::exists(p))
    });
    part.unwrap_or(p)
}
/// Für die Arbeit an den Bausteinen selbst: SKALD_LUA nennt den Ordner, aus dem sie statt aus dem Programm kommen
fn fresh(n: &str, seen: &Read) -> Option<String> {
    let p = Path::new(&std::env::var_os("SKALD_LUA")?).join(format!("{}.luau", n.strip_prefix("skald/")?));
    let s = std::fs::read_to_string(&p).ok()?;
    seen.borrow_mut().push(p);
    Some(s)
}
/// Tabellen aus toml-Dateien des Spiels, z. B. Dialoge
fn data(lua: &Lua, n: &str, packs: &Packages, seen: &Read) -> R<Value> {
    let p = packs.path(&format!("{n}.toml"));
    let Ok(s) = code::read(&p) else {
        return bad(format!("data(\"{n}\"): {} is missing", p.display()));
    };
    seen.borrow_mut().push(p);
    lua.to_value(&*code::table(n, &s)?)
}
