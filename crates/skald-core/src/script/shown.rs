use super::{R, access::with};
use crate::{
    assets::Assets,
    world::{Goto, World},
};
use mlua::{Function, Lua, Table};
use serde_json::{Map, Value};
use std::collections::BTreeSet;

const UNDER_WAY: &str = "_under_way";
const KEPT: [&str; 3] = ["_best", "_lang", "_test"];

pub(super) struct Begun {
    store: Map<String, Value>,
    first: String,
}
impl Begun {
    pub fn new(w: &World, a: &Assets) -> Self {
        Self { store: w.store.clone(), first: a.info.start.clone() }
    }
}
fn first(lua: &Lua) -> String {
    lua.app_data_ref::<Begun>().map(|b| b.first.clone()).unwrap_or_default()
}
fn go(lua: &Lua, scene: Option<String>, mut store: Map<String, Value>, under_way: bool) -> R<()> {
    with(lua, |w| {
        for k in KEPT {
            match w.store.get(k) {
                Some(v) => drop(store.insert(k.into(), v.clone())),
                None => drop(store.remove(k)),
            }
        }
        store.remove(UNDER_WAY);
        if under_way {
            store.insert(UNDER_WAY.into(), true.into());
        }
        let scene = scene.unwrap_or_else(|| w.scene_name.clone());
        w.goto = Some(Goto::restored(scene, store));
    })
}
pub(super) fn register(lua: &Lua) -> R<()> {
    let t = lua.create_table()?;
    t.set("first", lua.create_function(|lua, ()| Ok(first(lua)))?)?;
    let again = |lua: &Lua, ()| {
        let store = lua.app_data_ref::<Begun>().map(|b| b.store.clone()).unwrap_or_default();
        go(lua, None, store, true)
    };
    t.set("again", lua.create_function(again)?)?;
    let fresh = |lua: &Lua, (scene, under_way): (Option<String>, bool)| {
        go(lua, Some(scene.unwrap_or_else(|| first(lua))), Map::new(), under_way)
    };
    t.set("fresh", lua.create_function(fresh)?)?;
    t.set("wipe", lua.create_function(|lua, ()| with(lua, |w| w.ui.items.clear()))?)?;
    lua.globals().set("_screens", t)
}
fn opens(text: &str) -> bool {
    let Ok(all) = text.parse::<toml::Table>() else { return false };
    let Some(head) = all.get("screen").and_then(toml::Value::as_table) else { return false };
    let on = |k: &str| head.get(k).and_then(toml::Value::as_bool) == Some(true);
    let says = |k: &str| head.get(k).and_then(toml::Value::as_str).is_some_and(|t| !t.is_empty());
    on("start") || on("begin") || says("action") || says("event")
}
pub(super) fn screens(a: &Assets) -> Vec<String> {
    let short = |file: String| Some(file.strip_prefix("screens/")?.strip_suffix(".toml")?.to_string());
    let below = a.below("screens", "toml").into_iter().filter_map(short);
    let all: BTreeSet<String> = a.list("screens", "toml").into_iter().chain(below).collect();
    let on = |name: &String| a.text(&format!("screens/{name}.toml")).is_ok_and(|text| opens(&text));
    all.into_iter().filter(on).collect()
}
pub(super) fn show(lua: &Lua, names: &[String]) -> R<()> {
    if names.is_empty() {
        return Ok(());
    }
    let require: Function = lua.globals().get("require")?;
    let start: Function = require.call::<Table>("skald/ui/opens")?.get("start")?;
    start.call(names)
}

#[test]
fn only_a_screen_that_says_so_opens_by_itself() {
    let on = ["start = true", "begin = true", "action = \"pause\"", "event = \"won\""];
    on.iter().for_each(|line| assert!(opens(&format!("[screen]\n{line}\n")), "{line}"));
    let off = ["[screen]\nstart = false\n", "start = true\n", "[screen]\nstart =", "[screen]\naction = \"\"\n", ""];
    off.iter().for_each(|text| assert!(!opens(text), "{text}"));
}
