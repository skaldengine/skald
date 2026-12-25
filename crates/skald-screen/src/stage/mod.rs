mod frame;
mod look;

pub use frame::{Frame, Placed, Trouble, Wrong};
pub use look::{Ask, Look, Size, Theme, Word};

use crate::{Screen, What, key};
use anyhow::{Result, anyhow};
use mlua::{Function, Lua, LuaSerdeExt, MultiValue, Table, Value, serde::SerializeOptions};
use serde::Serialize;
use std::{cell::RefCell, collections::BTreeSet, rc::Rc};

type R<T> = mlua::Result<T>;

const MODULES: &[(&str, &str)] = &[
    ("skald/ui", include_str!("../../../skald-core/lua/ui.luau")),
    ("skald/ui/layout", include_str!("../../../skald-core/lua/ui/layout.luau")),
    ("skald/ui/focus", include_str!("../../../skald-core/lua/ui/focus.luau")),
    ("skald/ui/pieces", include_str!("../../../skald-core/lua/ui/pieces.luau")),
    ("skald/ui/screen", include_str!("../../../skald-core/lua/ui/screen.luau")),
    ("skald/motion", include_str!("../../../skald-core/lua/motion.luau")),
];
const PRELUDE: &str = include_str!("../../../skald-core/lua/prelude.luau");
const STEP: f64 = 0.1;
const STEPS: usize = 40;

#[derive(Clone, Debug, PartialEq)]
pub struct Call {
    pub name: String,
    pub args: Vec<serde_json::Value>,
}
pub struct Stage {
    lua: Lua,
    host: Table,
    api: Table,
    size: Size,
    calls: Rc<RefCell<Vec<Call>>>,
}

fn cause(e: &mlua::Error) -> &mlua::Error {
    match e {
        mlua::Error::CallbackError { cause: inner, .. } => cause(inner),
        e => e,
    }
}
fn clean(e: mlua::Error) -> anyhow::Error {
    let text = cause(&e).to_string();
    let lines = text.lines().take_while(|l| !l.starts_with("stack traceback"));
    let lines: Vec<&str> = lines.map(|l| l.trim_start_matches("runtime error: ").trim()).collect();
    anyhow!(lines.join(" "))
}
fn plain<T: Serialize>(lua: &Lua, v: &T) -> R<Value> {
    lua.to_value_with(v, SerializeOptions::new().set_array_metatable(false))
}
fn load(lua: &Lua, name: &str) -> R<Function> {
    let Some((_, text)) = MODULES.iter().find(|m| m.0 == name) else {
        return Err(mlua::Error::runtime(format!("require(\"{name}\") does not work while a screen is only laid out")));
    };
    lua.load(*text).set_name(format!("={name}.luau")).into_function()
}
fn word(v: Value) -> Option<Word> {
    match v {
        Value::Integer(n) => Some(Word::Number(n as f64)),
        Value::Number(n) => Some(Word::Number(n)),
        Value::Nil => None,
        v => v.to_string().ok().map(Word::Text),
    }
}
fn style_size(look: &dyn Look, name: &str) -> R<f64> {
    look.style(name).ok_or_else(|| mlua::Error::runtime(format!("ui.toml has no style '{name}'")))
}
fn host(lua: &Lua, look: &Rc<dyn Look>, size: Size, calls: &Rc<RefCell<Vec<Call>>>) -> R<Table> {
    let host = lua.create_table()?;
    host.set("width", size.units())?;
    host.set("rtl", size.rtl)?;
    host.set("text", size.text)?;
    host.set("language", "en")?;
    host.set("data", lua.create_table()?)?;
    let theme = look.theme();
    host.set("color", plain(lua, &theme.color)?)?;
    host.set("box", plain(lua, &theme.boxes)?)?;
    let l = look.clone();
    let measure = move |lua: &Lua, (text, o): (String, Value)| {
        let ask: Ask = lua.from_value(o)?;
        style_size(&*l, &ask.style)?;
        let [w, h] = l.size(&text, &ask);
        Ok((w, h))
    };
    host.set("size", lua.create_function(measure)?)?;
    let l = look.clone();
    host.set("style", lua.create_function(move |_, name: String| style_size(&*l, &name))?)?;
    let l = look.clone();
    let picture = move |_: &Lua, name: String| match l.picture(&name) {
        Some([w, h]) => Ok((w, h)),
        None => Err(mlua::Error::runtime(format!("the folder ui/ has no picture '{name}'"))),
    };
    host.set("picture", lua.create_function(picture)?)?;
    let l = look.clone();
    let say = move |_: &Lua, (key, source, get): (String, String, Function)| {
        Ok(l.say(&key, &source, &|n| word(get.call::<Value>(n).ok()?)))
    };
    host.set("say", lua.create_function(say)?)?;
    host.set("load", lua.create_function(|lua, name: String| load(lua, &name))?)?;
    let log = calls.clone();
    let called = move |lua: &Lua, (name, args): (String, MultiValue)| {
        let args = args.into_iter().map(|v| lua.from_value(v)).collect::<R<Vec<serde_json::Value>>>()?;
        let used = args.iter().rposition(|a| !a.is_null()).map_or(0, |i| i + 1);
        let args = args.into_iter().take(used).collect();
        log.borrow_mut().push(Call { name, args });
        Ok(())
    };
    host.set("called", lua.create_function(called)?)?;
    Ok(host)
}

impl Stage {
    pub fn new(look: Rc<dyn Look>, size: Size) -> Result<Self> {
        Self::build(&look, size).map_err(clean)
    }
    fn build(look: &Rc<dyn Look>, size: Size) -> R<Self> {
        let lua = Lua::new();
        let calls = Rc::new(RefCell::new(vec![]));
        let host = host(&lua, look, size, &calls)?;
        lua.load(PRELUDE).set_name("=skald/prelude.luau").exec()?;
        let api = lua.load(include_str!("stage.luau")).set_name("=stage.luau").call::<Table>(host.clone())?;
        Ok(Self { lua, host, api, size, calls })
    }
    pub fn show(&self, screen: &Screen, values: &toml::Table) -> Result<()> {
        self.open(screen, values).and_then(|_| self.steps()).map_err(clean)
    }
    fn open(&self, screen: &Screen, values: &toml::Table) -> R<()> {
        self.know(screen)?;
        self.host.set("values", plain(&self.lua, values)?)?;
        let silent = |k: &str| matches!(k, "draw" | "make");
        let uses = screen.uses().into_iter().filter(|u| u.what == What::Function);
        let (quiet, loud): (Vec<_>, Vec<_>) = uses.partition(|u| silent(u.key));
        let mut quiet: BTreeSet<String> = quiet.into_iter().map(|u| u.name).collect();
        let mut loud: BTreeSet<String> = loud.into_iter().map(|u| u.name).filter(|n| n != "close").collect();
        for b in &screen.blocks {
            let bound = b.values.iter().filter(|(k, _)| key(b.kind, k).is_some_and(|k| k.is_call()));
            for (k, v) in bound {
                let list = if silent(k) { &mut quiet } else { &mut loud };
                list.extend(v.as_str().and_then(crate::whole).into_iter().flat_map(|n| words(values, n)));
            }
        }
        loud.remove("close");
        let list = |all: BTreeSet<String>| self.lua.create_sequence_from(all);
        let show = self.api.get::<Function>("show")?;
        show.call((screen.name.as_str(), list(loud)?, list(quiet)?))
    }
    fn know(&self, screen: &Screen) -> R<()> {
        let name = format!("screens/{}", screen.name);
        self.host.get::<Table>("data")?.set(name, plain(&self.lua, screen.raw())?)
    }
    pub fn add(&self, screen: &Screen) -> Result<()> {
        self.know(screen).map_err(clean)
    }
    pub fn run(&self, luau: &str) -> Result<()> {
        self.lua.load(luau).set_name("=script").exec().and_then(|_| self.steps()).map_err(clean)
    }
    pub fn values(&self, values: &toml::Table) -> Result<()> {
        let set = || -> R<()> { self.host.set("values", plain(&self.lua, values)?) };
        set().and_then(|_| self.steps()).map_err(clean)
    }
    pub fn press(&self, action: &str) -> Result<()> {
        self.step(1.0 / 60.0, Some(action)).and_then(|_| self.steps()).map_err(clean)
    }
    fn step(&self, secs: f64, action: Option<&str>) -> R<()> {
        self.api.get::<Function>("step")?.call((secs, action))
    }
    fn steps(&self) -> R<()> {
        (0..STEPS).try_for_each(|_| self.step(STEP, None))
    }
    pub fn calls(&self) -> Vec<Call> {
        self.calls.take()
    }
    pub fn frame(&self) -> Result<Frame> {
        let read = || -> R<Frame> {
            let blocks = self.api.get::<Function>("blocks")?.call::<Value>(())?;
            let mut blocks: Vec<Placed> = self.lua.from_value(blocks)?;
            blocks.iter_mut().for_each(|b| b.up = b.up.map(|i| i - 1));
            let drawn = self.api.get::<Function>("drawn")?.call::<Table>(())?;
            let drawn = drawn.sequence_values::<Value>().map(|v| self.lua.from_value(v?)).collect::<R<_>>()?;
            Ok(Frame { size: self.size, blocks, drawn })
        };
        read().map_err(clean)
    }
}
fn words(values: &toml::Table, name: &str) -> Vec<String> {
    fn inside(v: &toml::Value, name: &str, out: &mut Vec<String>) {
        match v {
            toml::Value::Table(t) => {
                out.extend(t.get(name).and_then(toml::Value::as_str).map(String::from));
                t.values().for_each(|v| inside(v, name, out));
            }
            toml::Value::Array(a) => a.iter().for_each(|v| inside(v, name, out)),
            _ => {}
        }
    }
    let mut out = vec![];
    inside(&toml::Value::Table(values.clone()), name, &mut out);
    out
}
pub fn arrange(screen: &Screen, values: &toml::Table, look: Rc<dyn Look>, size: Size) -> Result<Frame> {
    let stage = Stage::new(look, size)?;
    stage.show(screen, values)?;
    stage.frame()
}
