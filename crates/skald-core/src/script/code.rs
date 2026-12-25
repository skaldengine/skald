//! Übersetzte Skripte und gelesene Tabellen, für alle Szenen gemeinsam. Der Thread der nächsten Szene füllt den Vorrat,
//! damit der Szenenwechsel selbst nichts mehr zu übersetzen hat.
use super::{R, files::all_std};
use crate::{files, tally};
use mlua::{
    Lua,
    chunk::{Chunk, ChunkMode, Compiler},
};
use skald_packages::Packages;
use skald_work::part;
use std::{
    collections::{BTreeSet, HashMap},
    path::{Path, PathBuf},
    sync::{Arc, LazyLock, Mutex, PoisonError},
};
use toml::de::{DeTable, DeValue};

/// Was aus einem Text wurde. Ändert sich der Text, gilt es nicht mehr
struct Kept<T> {
    from: String,
    made: Arc<T>,
}
type Store<T> = LazyLock<Mutex<HashMap<String, Kept<T>>>>;
static CODE: Store<Vec<u8>> = LazyLock::new(Default::default);
static DATA: Store<toml::Table> = LazyLock::new(Default::default);

fn keep<T, E>(store: &Store<T>, name: &str, text: &str, make: impl FnOnce() -> Result<T, E>) -> Result<Arc<T>, E> {
    let lock = || store.lock().unwrap_or_else(PoisonError::into_inner);
    if let Some(k) = lock().get(name).filter(|k| k.from == text) {
        return Ok(k.made.clone());
    }
    let made = Arc::new(make()?);
    lock().insert(name.into(), Kept { from: text.into(), made: made.clone() });
    Ok(made)
}
/// Tabellen von Luau selbst. Ihre Funktionen darf der Übersetzer beim Laden nachschlagen, sie ändern sich nie
const FIXED: [&str; 8] = ["math", "string", "table", "vector", "coroutine", "bit32", "buffer", "utf8"];

/// Alles andere kann sich ändern (`time.now`, `store.gold`, eine Tabelle aus einem anderen Skript): Der Übersetzer muss
/// jedes Mal nachsehen. Er kennt nur eine Liste der Veränderlichen, also bekommt er jedes Wort des Textes
fn compiler(text: &str) -> Compiler {
    let words = text
        .split(|c: char| !c.is_ascii_alphanumeric() && c != '_')
        .filter(|w| w.starts_with(|c: char| c.is_ascii_alphabetic() || c == '_') && !FIXED.contains(w) && w.len() < 60);
    let words: BTreeSet<&str> = words.collect();
    Compiler::new()
        .set_optimization_level(2)
        .set_type_info_level(1)
        .set_mutable_globals(words)
        .set_disabled_builtins(["math.lerp", "vector.lerp"])
}
/// Für kurze Texte von außen (`skald eval`): nichts nachschlagen, nichts umbauen
pub(super) fn plain() -> Compiler {
    Compiler::new().set_optimization_level(0)
}
/// Ein Stück Skript, fertig übersetzt. `name` steht in Fehlermeldungen
pub(super) fn chunk<'a>(lua: &Lua, name: &str, text: &'a str) -> Chunk<'a> {
    let made = keep(&CODE, name, text, || {
        part!("compile");
        tally::add("script compiled", 1);
        compiler(text).compile(text)
    });
    match made {
        Ok(b) => lua.load(b.to_vec()).set_mode(ChunkMode::Binary),
        // Luau meldet den Fehler noch einmal, dann mit Datei und Zeile
        Err(_) => lua.load(text),
    }
    .set_name(format!("={name}"))
}
/// Eine TOML-Tabelle, `name` ohne Endung
pub(super) fn table(name: &str, text: &str) -> R<Arc<toml::Table>> {
    keep(&DATA, name, text, || text.parse())
        .map_err(|e: toml::de::Error| mlua::Error::runtime(format!("{name}.toml: {e}")))
}
/// Zeilen, in denen die Einträge der Liste `key` beginnen, damit eine Auskunft die Stelle nennen kann
pub(super) fn lines(text: &str, key: &str) -> Vec<usize> {
    let Ok(all) = DeTable::parse(text) else { return vec![] };
    let list = all.get_ref().iter().find(|(k, _)| &**k.get_ref() == key).map(|(_, v)| v.get_ref());
    let Some(DeValue::Array(list)) = list else { return vec![] };
    list.iter().map(|v| text[..v.span().start].matches('\n').count() + 1).collect()
}
/// Name eines Skripts, wie `require` ihn bildet
pub(super) fn module(n: &str) -> String {
    format!("scripts/{n}.luau")
}
/// Texte für den nächsten Szenenwechsel. Danach zählt wieder, was auf der Platte steht
static READ: LazyLock<Mutex<HashMap<PathBuf, String>>> = LazyLock::new(Default::default);

fn ahead() -> std::sync::MutexGuard<'static, HashMap<PathBuf, String>> {
    READ.lock().unwrap_or_else(PoisonError::into_inner)
}
pub(super) fn read(p: &Path) -> std::io::Result<String> {
    let ready = ahead().get(p).cloned();
    ready.map_or_else(|| files::read_to_string(p), Ok)
}
/// Vorgelesenes vergessen
pub(super) fn forget() {
    ahead().clear();
}
/// Alle Skripte eines Spiels lesen und übersetzen, dazu die Ordner mit Tabellen, die es schon benutzt hat.
/// Fehler zeigen sich erst beim Benutzen
pub(super) fn warm(packs: &Packages) {
    let game = packs.game.as_path();
    let make = |name: &str, text: &str| drop(keep(&CODE, name, text, || compiler(text).compile(text)));
    all_std().for_each(|(n, text)| make(&format!("{n}.luau"), text));
    let known: Vec<String> = DATA.lock().unwrap_or_else(PoisonError::into_inner).keys().cloned().collect();
    let dirs: BTreeSet<PathBuf> = known.iter().filter_map(|n| game.join(n).parent().map(Path::to_path_buf)).collect();
    let tables = dirs.iter().filter(|d| *d != game).flat_map(files::list);
    for p in files::walk(game.join("scripts")).into_iter().chain(tables) {
        let kind = p.extension().unwrap_or_default().to_owned();
        let Ok(rel) = p.strip_prefix(game) else { continue };
        let name = rel.to_string_lossy().replace('\\', "/");
        if kind != "luau" && kind != "toml" {
            continue;
        }
        let Ok(text) = files::read_to_string(&p) else { continue };
        match name.strip_suffix(".toml") {
            Some(n) => drop(table(n, &text)),
            None => make(&name, &text),
        }
        ahead().insert(game.join(name), text);
    }
    for p in packs.list.iter() {
        for f in files::walk(p.dir.join("scripts")).into_iter().chain(files::list(p.dir.join("parts"))) {
            let Ok(text) = files::read_to_string(&f) else { continue };
            ahead().insert(f, text);
        }
    }
}
