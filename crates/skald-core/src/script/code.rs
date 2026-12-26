use super::{R, debug, files::all_std};
use crate::{files, tally};
use mlua::{
    FromLuaMulti, Function, Lua,
    chunk::{Chunk, ChunkMode, Compiler},
};
use skald_packages::Packages;
use skald_work::{part, rest};
use std::{
    collections::{BTreeSet, HashMap},
    path::{Path, PathBuf},
    sync::{Arc, LazyLock, Mutex, PoisonError},
};
use toml::de::{DeTable, DeValue};

struct Kept<T> {
    from: String,
    made: Arc<T>,
}
type Store<T> = LazyLock<Mutex<HashMap<String, Kept<T>>>>;
static CODE: Store<Vec<u8>> = LazyLock::new(Default::default);
static SLOW: Store<Vec<u8>> = LazyLock::new(Default::default);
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
const FIXED: [&str; 8] = ["math", "string", "table", "vector", "coroutine", "bit32", "buffer", "utf8"];

fn is_own_word(text: &str, word: &str) -> bool {
    let part = |c: char| c.is_ascii_alphanumeric() || c == '_';
    text.match_indices(word).any(|(at, _)| {
        let before = &text[..at];
        let member = before.ends_with(['.', ':']) && !before.ends_with("..");
        !member && !before.ends_with(part) && !text[at + word.len()..].starts_with(part)
    })
}
fn compiler(text: &str) -> Compiler {
    let own_lerp = is_own_word(text, "lerp");
    let slow: &[&str] = if own_lerp && text.contains(".lerp") { &["math", "vector"] } else { &[] };
    let words = text
        .split(|c: char| !c.is_ascii_alphanumeric() && c != '_')
        .filter(|w| w.starts_with(|c: char| c.is_ascii_alphabetic() || c == '_') && !FIXED.contains(w) && w.len() < 60)
        .filter(|w| own_lerp || *w != "lerp")
        .chain(slow.iter().copied());
    let words: BTreeSet<&str> = words.collect();
    Compiler::new()
        .set_optimization_level(2)
        .set_type_info_level(1)
        .set_mutable_globals(words)
        .set_disabled_builtins(["math.lerp", "vector.lerp"])
}
pub(super) fn slow(text: &str) -> Compiler {
    compiler(text).set_optimization_level(0).set_debug_level(2)
}
pub(super) fn plain() -> Compiler {
    Compiler::new().set_optimization_level(0)
}
pub(super) fn chunk<'a>(lua: &Lua, name: &str, text: &'a str) -> Chunk<'a> {
    let debugged = debug::attached();
    let made = keep(if debugged { &SLOW } else { &CODE }, name, text, || {
        part!("compile");
        tally::add("script compiled", 1);
        if debugged { slow(text).compile(text) } else { compiler(text).compile(text) }
    });
    match made {
        Ok(b) => lua.load(b.to_vec()).set_mode(ChunkMode::Binary),
        Err(_) => lua.load(text),
    }
    .set_name(format!("={name}"))
}
pub(super) fn load(lua: &Lua, name: &str, text: &str) -> R<Function> {
    let f = chunk(lua, name, text).into_function()?;
    debug::loaded(lua, name, &f);
    Ok(f)
}
pub(super) fn run<T: FromLuaMulti>(lua: &Lua, name: &str, text: &str) -> R<T> {
    load(lua, name, text)?.call(())
}
pub(super) fn table(name: &str, text: &str) -> R<Arc<toml::Table>> {
    keep(&DATA, name, text, || text.parse())
        .map_err(|e: toml::de::Error| mlua::Error::runtime(format!("{name}.toml: {e}")))
}
pub(super) fn lines(text: &str, key: &str) -> Vec<usize> {
    let Ok(all) = DeTable::parse(text) else { return vec![] };
    let list = all.get_ref().iter().find(|(k, _)| &**k.get_ref() == key).map(|(_, v)| v.get_ref());
    let Some(DeValue::Array(list)) = list else { return vec![] };
    list.iter().map(|v| text[..v.span().start].matches('\n').count() + 1).collect()
}
pub(super) fn module(n: &str) -> String {
    format!("scripts/{n}.luau")
}
static READ: LazyLock<Mutex<HashMap<PathBuf, String>>> = LazyLock::new(Default::default);

fn ahead() -> std::sync::MutexGuard<'static, HashMap<PathBuf, String>> {
    READ.lock().unwrap_or_else(PoisonError::into_inner)
}
pub(super) fn read(p: &Path) -> std::io::Result<String> {
    let ready = ahead().get(p).cloned();
    ready.map_or_else(|| files::read_to_string(p), Ok)
}
pub(super) fn forget() {
    ahead().clear();
}
pub(super) async fn warm(packs: &Packages) {
    let game = packs.game.as_path();
    let make = |name: &str, text: &str| drop(keep(&CODE, name, text, || compiler(text).compile(text)));
    for (n, text) in all_std().collect::<Vec<_>>() {
        make(&format!("{n}.luau"), text);
        rest().await;
    }
    let known: Vec<String> = DATA.lock().unwrap_or_else(PoisonError::into_inner).keys().cloned().collect();
    let dirs: BTreeSet<PathBuf> = known.iter().filter_map(|n| game.join(n).parent().map(Path::to_path_buf)).collect();
    let tables = dirs.iter().filter(|d| *d != game).flat_map(files::list);
    let all: Vec<PathBuf> = files::walk(game.join("scripts")).into_iter().chain(tables).collect();
    for p in all {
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
        rest().await;
    }
    for p in packs.list.iter() {
        for f in p.walk("scripts").into_iter().chain(p.list("parts")).chain(p.list("components")) {
            let Ok(text) = files::read_to_string(&f) else { continue };
            ahead().insert(f, text);
            rest().await;
        }
    }
}
