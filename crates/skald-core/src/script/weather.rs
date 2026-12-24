//! `world.weather` und `world.sky`: Wetter und Tageszeit lesen und ändern.
use super::{
    access::{V3, attempt, with},
    env::{given, names, number, plain},
    error::{bad, err},
};
use crate::{
    weather::{SkyDesc, Weather},
    world::World,
};
use anyhow::{Context, Result, ensure};
use mlua::{BorrowedStr, Lua, LuaSerdeExt, UserData, UserDataMethods, Value};
use serde_json::{Value as Json, json};

pub(super) struct WeatherU;
impl UserData for WeatherU {
    fn add_methods<M: UserDataMethods<Self>>(m: &mut M) {
        // Neue Lage, sie zieht in so vielen Sekunden herauf
        m.add_method("set", |lua, _, (name, seconds): (String, Option<f32>)| {
            attempt(lua, |w| w.set_weather(&name, seconds.unwrap_or(30.0)).map_err(err))
        });
        m.add_method("strike", |lua, _, at: V3| attempt(lua, |w| w.strike(at.0).map_err(err)));
        // Wie dicht die Wolken an einem Ort sind, 0 bis 1
        m.add_method("cloud", |lua, _, at: V3| attempt(lua, |w| w.cloud_at(at.0).map_err(err)));
        m.add_meta_method("__index", |lua, _, k: BorrowedStr| {
            if k == "wind" {
                return with(lua, |w| V3(w.wind()))?.into_lua_value(lua);
            }
            // Meist fragt ein Skript jedes Bild nach einer Zahl: dann ohne den Umweg über den Text aller Werte
            let short = attempt(lua, |w| w.weather_desc().map(|_| reading(&w.weather, &k)).map_err(err))?;
            if let Some(v) = short {
                return Ok(Value::Number(v.into()));
            }
            let j = attempt(lua, |w| w.weather_desc().map(|_| readings(&w.weather)).map_err(err))?;
            pick(lua, &j, &k, "world.weather")
        });
        m.add_meta_method("__newindex", |lua, _, (k, v): (String, f32)| {
            attempt(lua, |w| w.set_ground(&k, v).map_err(err))
        });
    }
}
pub(super) struct SkyU;
impl UserData for SkyU {
    fn add_methods<M: UserDataMethods<Self>>(m: &mut M) {
        m.add_meta_method("__index", |lua, _, k: BorrowedStr| {
            if k == "sun" {
                let dir = attempt(lua, |w| w.sun().map_err(err))?;
                return V3(dir).into_lua_value(lua);
            }
            let short = with(lua, |w| plain(w.scene.sky.as_mut().and_then(|s| number_of(s, &k))))?;
            if let Some(v) = short {
                return Ok(Value::Number(v.into()));
            }
            let j = attempt(lua, |w| w.sky_json().map_err(err))?;
            pick(lua, &j, &k, "world.sky")
        });
        m.add_meta_method("__newindex", |lua, _, (k, v): (BorrowedStr, Value)| {
            if let Some(v) = given(&v)
                && with(lua, |w| {
                    let x = w.scene.sky.as_mut().and_then(|s| number_of(s, &k));
                    x.map(|x| *x = v).is_some()
                })?
            {
                return Ok(());
            }
            let v: Json = lua.from_value(v)?;
            attempt(lua, |w| w.set_sky(&k, v).map_err(err))
        });
    }
}
trait ToLua {
    fn into_lua_value(self, lua: &Lua) -> mlua::Result<Value>;
}
impl ToLua for V3 {
    fn into_lua_value(self, lua: &Lua) -> mlua::Result<Value> {
        mlua::IntoLua::into_lua(self, lua)
    }
}
fn pick(lua: &Lua, j: &Json, k: &str, who: &str) -> mlua::Result<Value> {
    match j.get(k) {
        Some(v) => lua.to_value(v),
        None => bad(format!("{who}.{k} does not exist. Available: {}", names(j.as_object().unwrap()))),
    }
}

fn number_of<'a>(s: &'a mut SkyDesc, k: &str) -> Option<&'a mut f32> {
    number!(s, k; time day latitude north speed haze ozone stars sun moon sun_size moon_size altitude adapt)
}
/// Alle Zahlen, die Skripte über das Wetter erfahren
fn numbers(w: &Weather) -> [(&'static str, f32); 12] {
    let n = &w.now;
    [
        ("progress", w.mix),
        ("rain", n.rain),
        ("snow", n.snow),
        ("hail", n.hail),
        ("sand", n.sand),
        ("clouds", n.clouds),
        ("lightning", n.lightning),
        ("wind_speed", w.wind.length()),
        ("wet", w.wet),
        ("puddles", w.puddles),
        ("snow_depth", w.snow_depth),
        ("open", w.open),
    ]
}
fn reading(w: &Weather, k: &str) -> Option<f32> {
    numbers(w).into_iter().find(|n| n.0 == k).map(|n| n.1).filter(|v| v.is_finite())
}
/// Was Skripte und `skald state` über das Wetter erfahren
pub fn readings(w: &Weather) -> Json {
    let mut all = json!({ "state": w.name });
    numbers(w).into_iter().for_each(|(k, v)| all[k] = v.into());
    all
}

impl World {
    fn set_ground(&mut self, k: &str, v: f32) -> Result<()> {
        self.weather_desc()?;
        ensure!(v.is_finite(), "world.weather.{k} has to be a number, not {v}");
        let w = &mut self.weather;
        match k {
            "wet" => w.ground_all(|w| w.wet = v.clamp(0.0, 1.0)),
            "puddles" => w.ground_all(|w| w.puddles = v.clamp(0.0, 1.0)),
            "snow_depth" => w.ground_all(|w| w.snow_depth = v.clamp(0.0, 0.6)),
            _ => anyhow::bail!(
                "world.weather.{k} cannot be set. Allowed: wet, puddles, snow_depth. Everything else comes from \
                 the state, change it with world.weather:set(name, seconds)"
            ),
        }
        Ok(())
    }
    pub fn sky_json(&self) -> Result<Json> {
        Ok(serde_json::to_value(self.scene.sky.as_ref().context("this scene has no [sky] table")?)?)
    }
    pub fn set_sky(&mut self, k: &str, v: Json) -> Result<()> {
        let mut j = self.sky_json()?;
        let o = j.as_object_mut().unwrap();
        ensure!(o.contains_key(k), "sky.{k} does not exist. Available: {}", names(o));
        o.insert(k.into(), v);
        self.scene.sky = Some(serde_json::from_value(j).with_context(|| format!("sky.{k}"))?);
        Ok(())
    }
}
