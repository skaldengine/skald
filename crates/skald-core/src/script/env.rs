//! Einzelne Werte der Szenenstimmung: `world.env.fog = 0.02`
use super::{
    access::{attempt, with},
    error::{bad, err},
};
use crate::world::{World, merge};
use anyhow::{Context, Result, ensure};
use mlua::{LuaSerdeExt, UserData, UserDataMethods, Value};
use serde_json::{Map, Value as Json};

pub(super) struct EnvU;
impl UserData for EnvU {
    fn add_methods<M: UserDataMethods<Self>>(m: &mut M) {
        m.add_meta_method("__index", |lua, _, k: String| {
            let j = with(lua, |w| serde_json::to_value(&w.scene.env))?.map_err(mlua::Error::external)?;
            match j.get(&k) {
                Some(v) => lua.to_value(v),
                None => bad(format!("world.env.{k} does not exist. Available: {}", names(j.as_object().unwrap()))),
            }
        });
        m.add_meta_method("__newindex", |lua, _, (k, v): (String, Value)| {
            let v: Json = lua.from_value(v)?;
            attempt(lua, |w| w.set_env(&k, v).map_err(err))
        });
    }
}
pub(super) fn names(o: &Map<String, Json>) -> String {
    o.keys().cloned().collect::<Vec<_>>().join(", ")
}
/// Ein Wert, wie ihn die Kamera sieht, mit allen Stimmungen
pub(super) fn here(lua: &mlua::Lua, k: &str) -> mlua::Result<Value> {
    let j = with(lua, |w| serde_json::to_value(w.env()))?.map_err(mlua::Error::external)?;
    j.get(k).map_or_else(|| bad(format!("env.{k} does not exist")), |v| lua.to_value(v))
}
impl World {
    pub fn set_env(&mut self, k: &str, v: Json) -> Result<()> {
        let mut j = serde_json::to_value(&self.scene.env)?;
        let o = j.as_object_mut().unwrap();
        ensure!(o.contains_key(k), "env.{k} does not exist. Available: {}", names(o));
        // Tabellen wie `grade` ändern nur, was darin genannt ist. Leeres aus Luau kommt als leere Tabelle an
        let list = o[k].is_array() && v.as_object().is_some_and(Map::is_empty);
        merge(&mut o[k], if list { Json::Array(vec![]) } else { v });
        let env = serde_json::from_value(j).with_context(|| format!("env.{k}"))?;
        self.moods.check_env(&env)?;
        self.scene.env = env;
        Ok(())
    }
}
