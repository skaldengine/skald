//! Dateien für Skripte: `require` für andere Skripte und die mitgelieferten Bausteine, `data` für Tabellen aus TOML.
use super::{R, code, error::bad};
use crate::{assets::Unsaved, files};
use mlua::{Lua, LuaSerdeExt, Table, Value};
use skald_packages::Packages;
use std::{
    cell::RefCell,
    collections::BTreeSet,
    path::{Path, PathBuf},
    rc::Rc,
};

/// Alle gelesenen Dateien, damit der Dev-Modus sie beobachten kann
pub(super) type Read = Rc<RefCell<Vec<PathBuf>>>;

/// Mitgelieferte Bausteine, erreichbar mit `require("skald/…")`
pub const STD: &[(&str, &str)] = &[
    ("skald/creature", include_str!("../../lua/creature.luau")),
    ("skald/crowd", include_str!("../../lua/crowd.luau")),
    ("skald/combat", include_str!("../../lua/combat.luau")),
    ("skald/camera", include_str!("../../lua/camera.luau")),
    ("skald/camera/moves", include_str!("../../lua/camera/moves.luau")),
    ("skald/traverse", include_str!("../../lua/traverse.luau")),
    ("skald/traverse/spray", include_str!("../../lua/traverse/spray.luau")),
    ("skald/platformer", include_str!("../../lua/platformer.luau")),
    ("skald/platformer/leap", include_str!("../../lua/platformer/leap.luau")),
    ("skald/topdown", include_str!("../../lua/topdown.luau")),
    ("skald/beast", include_str!("../../lua/beast.luau")),
    ("skald/mount", include_str!("../../lua/mount.luau")),
    ("skald/mount/gait", include_str!("../../lua/mount/gait.luau")),
    ("skald/mount/sky", include_str!("../../lua/mount/sky.luau")),
    ("skald/mount/nerve", include_str!("../../lua/mount/nerve.luau")),
    ("skald/mount/follow", include_str!("../../lua/mount/follow.luau")),
    ("skald/mount/look", include_str!("../../lua/mount/look.luau")),
    ("skald/drive", include_str!("../../lua/drive.luau")),
    ("skald/drive/camera", include_str!("../../lua/drive/camera.luau")),
    ("skald/drive/hud", include_str!("../../lua/drive/hud.luau")),
    ("skald/drive/shots", include_str!("../../lua/drive/shots.luau")),
    ("skald/drive/dash", include_str!("../../lua/drive/dash.luau")),
    ("skald/drive/aids", include_str!("../../lua/drive/aids.luau")),
    ("skald/fly", include_str!("../../lua/fly.luau")),
    ("skald/race", include_str!("../../lua/race.luau")),
    ("skald/race/ghost", include_str!("../../lua/race/ghost.luau")),
    ("skald/race/cup", include_str!("../../lua/race/cup.luau")),
    ("skald/race/online", include_str!("../../lua/race/online.luau")),
    ("skald/race/pit", include_str!("../../lua/race/pit.luau")),
    ("skald/race/replay", include_str!("../../lua/race/replay.luau")),
    ("skald/race/hud", include_str!("../../lua/race/hud.luau")),
    ("skald/race/strategy", include_str!("../../lua/race/strategy.luau")),
    ("skald/race/sky", include_str!("../../lua/race/sky.luau")),
    ("skald/race/workshop", include_str!("../../lua/race/workshop.luau")),
    ("skald/race/workshop_menu", include_str!("../../lua/race/workshop_menu.luau")),
    ("skald/race/series", include_str!("../../lua/race/series.luau")),
    ("skald/race/livery", include_str!("../../lua/race/livery.luau")),
    ("skald/race/drift", include_str!("../../lua/race/drift.luau")),
    ("skald/race/adapt", include_str!("../../lua/race/adapt.luau")),
    ("skald/pack", include_str!("../../lua/pack.luau")),
    ("skald/story", include_str!("../../lua/story.luau")),
    ("skald/ai", include_str!("../../lua/ai/init.luau")),
    ("skald/ai/mind", include_str!("../../lua/ai/mind.luau")),
    ("skald/ai/mood", include_str!("../../lua/ai/mood.luau")),
    ("skald/ai/squad", include_str!("../../lua/ai/squad.luau")),
    ("skald/ai/squad/turns", include_str!("../../lua/ai/squad/turns.luau")),
    ("skald/ai/squad/roles", include_str!("../../lua/ai/squad/roles.luau")),
    ("skald/ai/squad/moves", include_str!("../../lua/ai/squad/moves.luau")),
    ("skald/ai/squad/hunt", include_str!("../../lua/ai/squad/hunt.luau")),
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
    ("skald/menu/entry", include_str!("../../lua/menu/entry.luau")),
    ("skald/menu/row", include_str!("../../lua/menu/row.luau")),
    ("skald/menu/detail", include_str!("../../lua/menu/detail.luau")),
    ("skald/menu/page", include_str!("../../lua/menu/page.luau")),
    ("skald/menu/keys", include_str!("../../lua/menu/keys.luau")),
    ("skald/logic", include_str!("../../lua/logic.luau")),
    ("skald/dialogue/box", include_str!("../../lua/dialogue/box.luau")),
    ("skald/subtitles", include_str!("../../lua/subtitles.luau")),
    ("skald/earshot", include_str!("../../lua/earshot.luau")),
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
    ("skald/cutscene/actor", include_str!("../../lua/cutscene/actor.luau")),
    ("skald/cutscene/ease", include_str!("../../lua/cutscene/ease.luau")),
    ("skald/cutscene/lens", include_str!("../../lua/cutscene/lens.luau")),
    ("skald/cutscene/shots", include_str!("../../lua/cutscene/shots.luau")),
    ("skald/cutscene/rigs", include_str!("../../lua/cutscene/rigs.luau")),
    ("skald/motion", include_str!("../../lua/motion.luau")),
    ("skald/net", include_str!("../../lua/net.luau")),
    ("skald/ui", include_str!("../../lua/ui.luau")),
    ("skald/ui/layout", include_str!("../../lua/ui/layout.luau")),
    ("skald/ui/focus", include_str!("../../lua/ui/focus.luau")),
    ("skald/arms", include_str!("../../lua/arms/init.luau")),
    ("skald/arms/check", include_str!("../../lua/arms/check.luau")),
    ("skald/arms/desc", include_str!("../../lua/arms/desc.luau")),
    ("skald/arms/gun", include_str!("../../lua/arms/gun.luau")),
    ("skald/arms/kick", include_str!("../../lua/arms/kick.luau")),
    ("skald/arms/shell", include_str!("../../lua/arms/shell.luau")),
    ("skald/arms/blast", include_str!("../../lua/arms/blast.luau")),
    ("skald/ability", include_str!("../../lua/ability/init.luau")),
    ("skald/ability/desc", include_str!("../../lua/ability/desc.luau")),
    ("skald/ability/buffs", include_str!("../../lua/ability/buffs.luau")),
    ("skald/ability/kinds", include_str!("../../lua/ability/kinds.luau")),
    ("skald/ability/pace", include_str!("../../lua/ability/pace.luau")),
    ("skald/ability/run", include_str!("../../lua/ability/run.luau")),
    ("skald/shooter", include_str!("../../lua/shooter/init.luau")),
    ("skald/shooter/walk", include_str!("../../lua/shooter/walk.luau")),
    ("skald/shooter/fire", include_str!("../../lua/shooter/fire.luau")),
    ("skald/shooter/impact", include_str!("../../lua/shooter/impact.luau")),
    ("skald/shooter/carry", include_str!("../../lua/shooter/carry.luau")),
    ("skald/shooter/past", include_str!("../../lua/shooter/past.luau")),
    ("skald/shooter/show", include_str!("../../lua/shooter/show.luau")),
    ("skald/shooter/noise", include_str!("../../lua/shooter/noise.luau")),
    ("skald/shooter/far", include_str!("../../lua/shooter/far.luau")),
    ("skald/ai/gunner/ride", include_str!("../../lua/ai/gunner/ride.luau")),
    ("skald/shooter/ride", include_str!("../../lua/shooter/ride.luau")),
    ("skald/shooter/ride/desc", include_str!("../../lua/shooter/ride/desc.luau")),
    ("skald/shooter/ride/harm", include_str!("../../lua/shooter/ride/harm.luau")),
    ("skald/shooter/scope", include_str!("../../lua/shooter/scope.luau")),
    ("skald/shooter/keys", include_str!("../../lua/shooter/keys.luau")),
    ("skald/match/wire", include_str!("../../lua/match/wire.luau")),
    ("skald/match/drive", include_str!("../../lua/match/drive.luau")),
    ("skald/match/veil", include_str!("../../lua/match/veil.luau")),
    ("skald/match/crew", include_str!("../../lua/match/crew.luau")),
    ("skald/match/lobby", include_str!("../../lua/match/lobby.luau")),
    ("skald/match/honours", include_str!("../../lua/match/honours.luau")),
    ("skald/match/server", include_str!("../../lua/match/server.luau")),
    ("skald/match/hits", include_str!("../../lua/match/hits.luau")),
    ("skald/match/client", include_str!("../../lua/match/client.luau")),
    ("skald/match/online", include_str!("../../lua/match/online.luau")),
    ("skald/shooter/play", include_str!("../../lua/shooter/play.luau")),
    ("skald/shooter/skills", include_str!("../../lua/shooter/skills.luau")),
    ("skald/shooter/seat", include_str!("../../lua/shooter/seat.luau")),
    ("skald/shooter/hands", include_str!("../../lua/shooter/hands.luau")),
    ("skald/ai/gunner", include_str!("../../lua/ai/gunner.luau")),
    ("skald/ai/gunner/aim", include_str!("../../lua/ai/gunner/aim.luau")),
    ("skald/ai/gunner/legs", include_str!("../../lua/ai/gunner/legs.luau")),
    ("skald/ai/gunner/cover", include_str!("../../lua/ai/gunner/cover.luau")),
    ("skald/ai/gunner/wits", include_str!("../../lua/ai/gunner/wits.luau")),
    ("skald/match", include_str!("../../lua/match/init.luau")),
    ("skald/match/desc", include_str!("../../lua/match/desc.luau")),
    ("skald/match/flow", include_str!("../../lua/match/flow.luau")),
    ("skald/match/modes", include_str!("../../lua/match/modes.luau")),
    ("skald/match/flag", include_str!("../../lua/match/flag.luau")),
    ("skald/match/thing", include_str!("../../lua/match/thing.luau")),
    ("skald/match/bomb", include_str!("../../lua/match/bomb.luau")),
    ("skald/match/spawns", include_str!("../../lua/match/spawns.luau")),
    ("skald/match/board", include_str!("../../lua/match/board.luau")),
    ("skald/match/board/places", include_str!("../../lua/match/board/places.luau")),
    ("skald/match/board/talk", include_str!("../../lua/match/board/talk.luau")),
    ("skald/match/board/ride", include_str!("../../lua/match/board/ride.luau")),
    ("skald/match/board/bounds", include_str!("../../lua/match/board/bounds.luau")),
    ("skald/match/board/hall", include_str!("../../lua/match/board/hall.luau")),
    ("skald/match/bounds", include_str!("../../lua/match/bounds.luau")),
    ("skald/match/ring", include_str!("../../lua/match/ring.luau")),
    ("skald/match/fair", include_str!("../../lua/match/fair.luau")),
    ("skald/match/survivor", include_str!("../../lua/match/survivor.luau")),
    ("skald/match/board/ring", include_str!("../../lua/match/board/ring.luau")),
    ("skald/match/items", include_str!("../../lua/match/items.luau")),
    ("skald/match/gear", include_str!("../../lua/match/gear.luau")),
    ("skald/match/bag", include_str!("../../lua/match/bag.luau")),
    ("skald/match/loot", include_str!("../../lua/match/loot.luau")),
    ("skald/match/loot/bots", include_str!("../../lua/match/loot/bots.luau")),
    ("skald/match/loot/hand", include_str!("../../lua/match/loot/hand.luau")),
    ("skald/match/board/bag", include_str!("../../lua/match/board/bag.luau")),
    ("skald/match/places", include_str!("../../lua/match/places.luau")),
    ("skald/match/news", include_str!("../../lua/match/news.luau")),
    ("skald/match/ranks", include_str!("../../lua/match/ranks.luau")),
    ("skald/match/aims", include_str!("../../lua/match/aims.luau")),
    ("skald/match/replay", include_str!("../../lua/match/replay.luau")),
    ("skald/match/trials", include_str!("../../lua/match/trials.luau")),
    ("skald/match/watch", include_str!("../../lua/match/watch.luau")),
    ("skald/match/hues", include_str!("../../lua/match/hues.luau")),
    ("skald/match/board/heard", include_str!("../../lua/match/board/heard.luau")),
    ("skald/shooter/assist", include_str!("../../lua/shooter/assist.luau")),
    ("skald/match/board/watch", include_str!("../../lua/match/board/watch.luau")),
    ("skald/overview", include_str!("../../lua/overview.luau")),
    ("skald/builder", include_str!("../../lua/builder.luau")),
    ("skald/lines", include_str!("../../lua/lines.luau")),
    ("skald/charts", include_str!("../../lua/charts.luau")),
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
pub(super) fn register(lua: &Lua, packs: &Packages, unsaved: &Unsaved, seen: &Read) -> R<()> {
    let (g, loaded) = (lua.globals(), lua.create_table()?);
    lua.set_app_data(Loaded(loaded.clone()));
    let (dir, read) = (packs.clone(), seen.clone());
    g.set("require", lua.create_function(move |lua, n: String| require(lua, n, &loaded, &dir, &read))?)?;
    let dir = packs.clone();
    // Namen aller Tabellen eines Ordners, z. B. alle Waffen, auch die aus Paketen
    let names = move |_: &Lua, n: String| {
        let all = dir.dirs().chain([dir.game.as_path()]).flat_map(|d| crate::files::list(d.join(&n)));
        let all = all.filter(|p| p.extension().is_some_and(|x| x == "toml"));
        let all: BTreeSet<_> = all.filter_map(|p| Some(p.file_stem()?.to_string_lossy().into_owned())).collect();
        Ok(Vec::from_iter(all))
    };
    g.set("folder", lua.create_function(names)?)?;
    let dir = packs.clone();
    // Zeilen, in denen `[[key]]` in dieser Datei steht
    let lines = move |_: &Lua, (n, key): (String, String)| {
        Ok(code::read(&dir.path(&format!("{n}.toml"))).map_or(vec![], |s| code::lines(&s, &key)))
    };
    g.set("_lines", lua.create_function(lines)?)?;
    let (dir, new, read) = (packs.clone(), unsaved.clone(), seen.clone());
    g.set("data", lua.create_function(move |lua, n: String| data(lua, &n, &dir, &new, &read))?)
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
    let (dir, n) = (std::env::var_os("SKALD_LUA")?, n.strip_prefix("skald/")?);
    let at = |s: String| Path::new(&dir).join(s);
    let p = Some(at(format!("{n}.luau"))).filter(|p| p.is_file()).unwrap_or_else(|| at(format!("{n}/init.luau")));
    let s = std::fs::read_to_string(&p).ok()?;
    seen.borrow_mut().push(p);
    Some(s)
}
/// Tabellen aus toml-Dateien des Spiels, z. B. Dialoge
fn data(lua: &Lua, n: &str, packs: &Packages, unsaved: &Unsaved, seen: &Read) -> R<Value> {
    let rel = format!("{n}.toml");
    let p = packs.path(&rel);
    let Some(s) = unsaved.text(&rel).map(|s| s.to_string()).or_else(|| code::read(&p).ok()) else {
        return bad(format!("data(\"{n}\"): {} is missing", p.display()));
    };
    seen.borrow_mut().push(p);
    // Ohne Kennzeichen für Listen: table.clone soll auch mit ihnen gehen
    lua.to_value_with(&*code::table(n, &s)?, mlua::serde::SerializeOptions::new().set_array_metatable(false))
}
