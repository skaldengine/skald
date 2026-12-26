use super::{
    R, code,
    error::{bad, err},
    files::all_std,
    network,
};
use crate::{assets::Unsaved, files};
use mlua::{Lua, LuaSerdeExt, Table, Value};
use skald_packages::{Package, Packages, moved};
use std::{
    borrow::Cow,
    cell::RefCell,
    collections::{BTreeMap, BTreeSet},
    path::{Path, PathBuf},
    rc::Rc,
};

pub(super) type Read = Rc<RefCell<Vec<PathBuf>>>;
type Homes = BTreeMap<&'static str, String>;

struct Loaded(Table);

pub(super) fn loaded(lua: &Lua) -> Option<Table> {
    lua.app_data_ref::<Loaded>().map(|l| l.0.clone())
}
pub(super) fn register(lua: &Lua, packs: &Packages, unsaved: &Unsaved, seen: &Read) -> R<()> {
    let (g, loaded) = (lua.globals(), lua.create_table()?);
    lua.set_app_data(Loaded(loaded.clone()));
    network::register(lua, packs);
    let (dir, read, homes) = (packs.clone(), seen.clone(), homes(packs));
    g.set("require", lua.create_function(move |lua, n: String| require(lua, n, &loaded, &dir, &homes, &read))?)?;
    let dir = packs.clone();
    g.set("folder", lua.create_function(move |_, n: String| folder(&n, &dir))?)?;
    let dir = packs.clone();
    let lines = move |_: &Lua, (n, key): (String, String)| {
        let text = dir.path(&format!("{n}.toml")).and_then(|p| code::read(&p));
        Ok(text.map_or(vec![], |s| code::lines(&s, &key)))
    };
    g.set("_lines", lua.create_function(lines)?)?;
    let from = words(packs);
    let list = move |lua: &Lua, ()| lua.create_sequence_from(from.iter().map(String::as_str));
    g.set("_words", lua.create_function(list)?)?;
    let own = packs.clone();
    let replaces =
        move |_: &Lua, (kind, name, by): (String, String, String)| own.may_replace(&kind, &name, &by).map_err(err);
    g.set("_replaces", lua.create_function(replaces)?)?;
    let (dir, new, read) = (packs.clone(), unsaved.clone(), seen.clone());
    g.set("data", lua.create_function(move |lua, n: String| data(lua, &n, &dir, &new, &read))?)
}
fn words(packs: &Packages) -> Vec<String> {
    let engine = all_std().map(|(n, _)| *n).filter(|n| n.starts_with("skald/words/")).map(String::from);
    let brings = |p: &&Package| files::exists(p.dir.join("scripts/words.luau"));
    engine.chain(packs.list.iter().filter(brings).map(|p| format!("{}/words", p.info.name))).collect()
}
fn address<'a>(n: &'a str, packs: &Packages) -> Result<Cow<'a, str>, String> {
    let Some(whole) = n.strip_prefix('@') else { return Ok(n.into()) };
    let (name, file) = whole.split_once('/').map_or((whole, None), |(name, file)| (name, Some(file)));
    if name == "skald" {
        let alone = "write which module of the engine is meant, for example \"@skald/menu\"";
        return file.map(|_| whole.into()).ok_or_else(|| alone.into());
    }
    if !packs.list.iter().any(|p| p.info.name == name) {
        return Err(format!(
            "this game does not use a package '{name}'. If it is there, run: skald package add {name}. A script of the \
             game itself is named without the @"
        ));
    }
    Ok(file.map_or_else(|| format!("{name}/init").into(), |_| whole.into()))
}
fn homes(packs: &Packages) -> Homes {
    let brought = |(old, new)| {
        let new = address(new, packs).ok()?;
        found(packs, &new).is_ok_and(files::exists).then(|| (old, new.into_owned()))
    };
    moved::modules().filter_map(brought).collect()
}
fn missing(asked: &str, n: &str, p: &Path, packs: &Packages) -> String {
    if let Some(now) = moved::module(n) {
        return now;
    }
    let of = n.split_once('/').filter(|_| asked.starts_with('@'));
    let of = of.and_then(|(name, file)| Some((packs.list.iter().find(|p| p.info.name == name)?, file)));
    if let Some((p, file)) = of {
        return format!("the package '{}' has no scripts/{file}.luau in {}", p.info.name, p.dir.display());
    }
    let all = all_std().map(|s| s.0).filter(|n| n.matches('/').count() == 1).collect::<Vec<_>>().join(", ");
    format!("{} is missing. Included modules: {all}", p.display())
}
pub fn aliases(packs: &Packages) -> String {
    let own = [("skald", "./cache/types/skald".to_string()), ("game", "./scripts".to_string())];
    let all = packs.list.iter().map(|p| (p.info.name.as_str(), way(&packs.game, &p.dir.join("scripts"))));
    let all: BTreeMap<&str, String> = own.into_iter().chain(all).collect();
    let quiet = serde_json::json!({ "FunctionUnused": false });
    format!("{:#}\n", serde_json::json!({ "aliases": all, "languageMode": "nonstrict", "lint": quiet }))
}
fn way(from: &Path, to: &Path) -> String {
    let same = from.components().zip(to.components()).take_while(|(a, b)| a == b).count();
    if same == 0 {
        return to.to_string_lossy().replace('\\', "/");
    }
    let up = from.components().skip(same).map(|_| "..".to_string());
    let down = to.components().skip(same).map(|c| c.as_os_str().to_string_lossy().into_owned());
    let all = up.chain(down).collect::<Vec<_>>().join("/");
    if all.starts_with("..") { all } else { format!("./{all}") }
}
fn require(lua: &Lua, asked: String, loaded: &Table, packs: &Packages, homes: &Homes, seen: &Read) -> R<Value> {
    let n = match address(&asked, packs) {
        Ok(n) => n,
        Err(e) => return bad(format!("require(\"{asked}\"): {e}")),
    };
    let n = homes.get(n.as_ref()).map_or(n.as_ref(), String::as_str);
    if network::brings(n) {
        network::allow(lua, format_args!("require(\"{asked}\")"))?;
    }
    let have: Value = loaded.get(n)?;
    if !have.is_nil() {
        return Ok(have);
    }
    let v: Value = if let Some((_, s)) = all_std().find(|(k, _)| *k == n) {
        let own = fresh(n, seen);
        code::run(lua, &format!("{n}.luau"), own.as_deref().unwrap_or(s))?
    } else {
        let p = match found(packs, n) {
            Ok(p) => p,
            Err(e) => return bad(format!("require(\"{asked}\"): {e}")),
        };
        let Ok(s) = code::read(&p) else {
            return bad(format!("require(\"{asked}\"): {}", missing(&asked, n, &p, packs)));
        };
        seen.borrow_mut().push(p);
        code::run(lua, &code::module(n), &s)?
    };
    let v = if v.is_nil() { Value::Boolean(true) } else { v };
    loaded.set(n, &v)?;
    Ok(v)
}
pub(super) fn found(packs: &Packages, n: &str) -> std::io::Result<PathBuf> {
    let p = packs.path(&code::module(n))?;
    if files::exists(&p) {
        return Ok(p);
    }
    let part = n.split_once("/parts/").and_then(|(name, part)| {
        let pack = packs.list.iter().find(|p| p.info.name == name)?;
        pack.file(&format!("parts/{part}.luau"))
    });
    Ok(part.unwrap_or(p))
}
pub(super) fn owner<'a>(packs: &'a Packages, file: &str) -> Option<&'a Package> {
    let module = file.strip_prefix("scripts/").and_then(|f| f.strip_suffix(".luau"));
    let p = module.map_or_else(|| packs.path(file), |n| found(packs, n)).ok()?;
    packs.list.iter().find(|k| p.starts_with(&k.dir))
}
fn fresh(n: &str, seen: &Read) -> Option<String> {
    let (dir, n) = (std::env::var_os("SKALD_LUA")?, n.strip_prefix("skald/")?);
    let at = |s: String| Path::new(&dir).join(s);
    let p = Some(at(format!("{n}.luau"))).filter(|p| p.is_file()).unwrap_or_else(|| at(format!("{n}/init.luau")));
    let s = std::fs::read_to_string(&p).ok()?;
    seen.borrow_mut().push(p);
    Some(s)
}
fn folder(n: &str, packs: &Packages) -> R<Vec<String>> {
    let mut names = BTreeSet::new();
    if let Err(e) = packs.allows(n) {
        return bad(format!("folder(\"{n}\"): {e}"));
    }
    let own = [files::list(packs.game.join(n)), packs.lent_in(n)];
    for all in own.into_iter().chain(packs.list.iter().map(|p| p.list(n))) {
        let all = all.into_iter().filter(|p| p.extension().is_some_and(|x| x == "toml"));
        names.extend(all.filter_map(|p| Some(p.file_stem()?.to_string_lossy().into_owned())));
    }
    Ok(Vec::from_iter(names))
}
fn data(lua: &Lua, n: &str, packs: &Packages, unsaved: &Unsaved, seen: &Read) -> R<Value> {
    let rel = format!("{n}.toml");
    let p = match packs.path(&rel) {
        Ok(p) => p,
        Err(e) => return bad(format!("data(\"{n}\"): {e}")),
    };
    let Some(s) = unsaved.text(&rel).map(|s| s.to_string()).or_else(|| code::read(&p).ok()) else {
        return bad(format!("data(\"{n}\"): {} is missing", p.display()));
    };
    if !seen.borrow().contains(&p) {
        seen.borrow_mut().push(p);
    }
    lua.to_value_with(&*code::table(n, &s)?, mlua::serde::SerializeOptions::new().set_array_metatable(false))
}
