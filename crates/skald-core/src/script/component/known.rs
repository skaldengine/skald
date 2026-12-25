use super::super::{
    R, code,
    error::bad,
    object::{Found, gather},
    require::Read,
};
use crate::scene::object::{Component, Owner};
use mlua::{IntoLuaMulti, Lua, LuaSerdeExt, MultiValue, Table, Value, serde::SerializeOptions};
use serde::Serialize;
use skald_packages::Packages;
use std::{
    cell::{OnceCell, RefCell},
    path::PathBuf,
    rc::Rc,
};

macro_rules! built {
    ($($name:literal)*) => { &[$(($name, include_str!(concat!("../../../lua/components/", $name, ".luau")))),*] };
}
pub(in crate::script) const BUILT: &[(&str, &str)] = built![
    "bounce" "checkpoint" "clip" "door" "health" "hurt" "mind" "mover" "offer" "pickup" "spawn" "spin" "switch"
    "trigger" "use"
];

pub(super) struct Known {
    packs: Packages,
    read: Read,
    found: RefCell<OnceCell<Rc<Found>>>,
    used: RefCell<Vec<PathBuf>>,
}
impl Known {
    pub(super) fn new(packs: &Packages, read: &Read) -> Self {
        Self { packs: packs.clone(), read: read.clone(), found: Default::default(), used: Default::default() }
    }
    pub(super) fn all(&self) -> Rc<Found> {
        self.found.borrow().get_or_init(|| Rc::new(gather(&self.packs))).clone()
    }
    pub(super) fn forget(&self) {
        self.found.take();
    }
    pub(super) fn used(&self) -> Vec<PathBuf> {
        self.used.borrow().clone()
    }
    fn text(&self, c: &Component) -> R<String> {
        let path = match &c.from {
            Owner::Engine => {
                let built = BUILT.iter().find(|b| b.0 == c.name);
                return built.map_or_else(|| bad(format!("{} is not written in Luau", c.name)), |b| Ok(b.1.into()));
            }
            Owner::Game => self.packs.game.join(&c.file),
            Owner::Package(name) => {
                let Some(pack) = self.packs.list.iter().find(|p| p.info.name == *name) else {
                    return bad(format!("the package '{name}' is not there"));
                };
                pack.dir.join("components").join(format!("{}.luau", c.name))
            }
        };
        let text = code::read(&path).map_err(|e| mlua::Error::runtime(format!("{}: {e}", c.file)))?;
        if !self.used.borrow().contains(&path) {
            self.used.borrow_mut().push(path.clone());
            self.read.borrow_mut().push(path);
        }
        Ok(text)
    }
}
pub(super) fn known(lua: &Lua) -> R<Rc<Found>> {
    lua.app_data_ref::<Known>().map_or_else(|| bad("there are no components here"), |k| Ok(k.all()))
}
fn told(found: &Found, name: &str, problem: String) -> String {
    let file = format!("/{}.luau", name.rsplit(':').next().unwrap_or(name));
    found.failed.iter().find(|f| f.contains(&file)).cloned().unwrap_or(problem)
}
pub(in crate::script) fn is_own(lua: &Lua, name: &str) -> R<Result<bool, String>> {
    let found = known(lua)?;
    Ok(found.all.find(name).map(|c| !c.file.is_empty()).map_err(|problem| told(&found, name, problem)))
}
pub(super) fn plain<T: Serialize>(lua: &Lua, v: &T) -> R<Table> {
    let how =
        SerializeOptions::new().set_array_metatable(false).serialize_none_to_null(false).serialize_unit_to_null(false);
    match lua.to_value_with(v, how)? {
        Value::Table(t) => Ok(t),
        _ => lua.create_table(),
    }
}
fn kind(lua: &Lua, name: String) -> R<MultiValue> {
    let found = known(lua)?;
    let c = match found.all.find(&name) {
        Ok(c) => c,
        Err(problem) => return (Value::Nil, told(&found, &name, problem)).into_lua_multi(lua),
    };
    let t = lua.create_table()?;
    t.set("name", c.name.as_str())?;
    t.set("word", found.all.word(c))?;
    t.set("long", format!("{}:{}", c.from, c.name))?;
    t.set("engine", c.file.is_empty())?;
    t.set("file", c.file.as_str())?;
    t.set("main", c.main.as_deref())?;
    t.set("fields", plain(lua, &c.fields)?)?;
    t.into_lua_multi(lua)
}
pub(super) fn register(lua: &Lua, t: &Table) -> R<()> {
    t.set("kind", lua.create_function(kind)?)?;
    let run = |lua: &Lua, name: String| {
        let found = known(lua)?;
        let c = found.all.find(&name).map_err(mlua::Error::runtime)?;
        let text = match lua.app_data_ref::<Known>() {
            Some(k) => k.text(c)?,
            None => return bad("there are no components here"),
        };
        code::chunk(lua, &c.file, &text).eval::<Value>()
    };
    t.set("run", lua.create_function(run)?)?;
    let unknown = |lua: &Lua, (name, key): (String, String)| {
        let found = known(lua)?;
        let c = found.all.find(&name).map_err(mlua::Error::runtime)?;
        let at = crate::scene::object::At::new(&c.file, 0);
        let problem = c.read(&key, serde_json::Value::Null, &at).err();
        Ok(problem.map_or_else(|| format!("{} has no key '{key}'", c.name), |f| f.text))
    };
    t.set("unknown", lua.create_function(unknown)?)
}
