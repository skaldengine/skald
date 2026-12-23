//! Für Testspieler: einen Wert aus dem Spiel lesen, ohne etwas zu verändern oder aufzuzeichnen.
use super::{R, Script, error::clean};
use anyhow::Result;
use mlua::{LuaSerdeExt, ObjectLike, Value};
use serde_json::json;
use std::time::Instant;

impl Script {
    /// Ein Luau-Ausdruck als JSON. Vektoren werden zu drei Zahlen, Dinge zu ihrem Ort.
    pub fn ask(&self, code: &str) -> Result<serde_json::Value> {
        self.read(code).map_err(clean)
    }
    fn read(&self, code: &str) -> R<serde_json::Value> {
        self.clock.set(Instant::now());
        Ok(match self.lua.load(code).set_name("=probe").eval::<Value>()? {
            Value::Vector(v) => json!([v.x(), v.y(), v.z()]),
            Value::UserData(u) => match u.get::<Value>("pos")? {
                Value::Vector(v) => json!([v.x(), v.y(), v.z()]),
                _ => serde_json::Value::Null,
            },
            v => self.lua.from_value(v)?,
        })
    }
}
