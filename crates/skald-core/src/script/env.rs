//! Einzelne Werte der Szenenstimmung: `world.env.fog = 0.02`
//!
//! Skripte lesen und setzen sie oft jedes Bild. Eine einzelne Zahl nimmt deshalb den kurzen Weg über `number`. Alles
//! andere, Listen, Tabellen und Tippfehler, geht über den Text der ganzen Stimmung und sagt dabei, was es gibt.
use super::{
    R,
    access::{attempt, with},
    error::{bad, err},
    weather::{SkyU, WeatherU},
};
use crate::world::{World, merge};
use anyhow::{Context, Result, ensure};
use mlua::{AnyUserData, BorrowedStr, Lua, LuaSerdeExt, UserData, UserDataMethods, Value};
use serde_json::{Map, Value as Json};
use skald_render::Env;

/// `world.env`, `world.weather` und `world.sky`: jedes gibt es einmal, nicht bei jedem Zugriff neu
pub(super) struct Moody {
    pub env: AnyUserData,
    pub weather: AnyUserData,
    pub sky: AnyUserData,
}
impl Moody {
    pub fn keep(lua: &Lua) -> R<()> {
        let all = Self {
            env: lua.create_userdata(EnvU)?,
            weather: lua.create_userdata(WeatherU)?,
            sky: lua.create_userdata(SkyU)?,
        };
        lua.set_app_data(all);
        Ok(())
    }
    pub fn get(lua: &Lua, which: fn(&Self) -> &AnyUserData) -> R<AnyUserData> {
        lua.app_data_ref::<Self>().map_or_else(|| bad("there is no world"), |m| Ok(which(&m).clone()))
    }
}

/// Die genannte Zahl, wenn `$k` eine davon ist
macro_rules! number {
    ($of:expr, $k:expr; $($name:ident)*) => {{
        $(if $k == stringify!($name) {
            return Some(&mut $of.$name);
        })*
        None
    }};
}
pub(super) use number;

fn number_of<'a>(e: &'a mut Env, k: &str) -> Option<&'a mut f32> {
    number!(e, k; sun_angle sun_height sun_strength sun_size sun_disc sky_turn sky sky_look indoor clouds aurora fog
        fog_height fog_own fog_sky fog_fade fog_back fog_far dust snowfall wind exposure saturation contrast vignette
        snow_cover)
}
/// Was im Text einer Stimmung nicht stehen kann, unendlich und keine Zahl, geht den langen Weg
pub(super) fn plain(x: Option<&mut f32>) -> Option<f32> {
    x.map(|x| *x).filter(|x| x.is_finite())
}
/// Eine Zahl aus einem Skript, so wie sie über den Text ankäme
pub(super) fn given(v: &Value) -> Option<f32> {
    match v {
        Value::Integer(v) => Some(*v as f32),
        Value::Number(v) => v.is_finite().then_some(*v as f32),
        _ => None,
    }
}

pub(super) struct EnvU;
impl UserData for EnvU {
    fn add_methods<M: UserDataMethods<Self>>(m: &mut M) {
        m.add_meta_method("__index", |lua, _, k: BorrowedStr| {
            if let Some(v) = with(lua, |w| plain(number_of(&mut w.scene.env, &k)))? {
                return Ok(Value::Number(v.into()));
            }
            let k = &*k;
            let j = with(lua, |w| serde_json::to_value(&w.scene.env))?.map_err(mlua::Error::external)?;
            match j.get(k) {
                Some(v) => lua.to_value(v),
                None => bad(format!("world.env.{k} does not exist. Available: {}", names(j.as_object().unwrap()))),
            }
        });
        m.add_meta_method("__newindex", |lua, _, (k, v): (BorrowedStr, Value)| {
            if let Some(v) = given(&v)
                && attempt(lua, |w| w.set_env_number(&k, v).map_err(err))?
            {
                return Ok(());
            }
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
    let mut e = with(lua, |w| w.env())?;
    if let Some(v) = plain(number_of(&mut e, k)) {
        return Ok(Value::Number(v.into()));
    }
    let j = serde_json::to_value(e).map_err(mlua::Error::external)?;
    j.get(k).map_or_else(|| bad(format!("env.{k} does not exist")), |v| lua.to_value(v))
}
impl World {
    /// Dasselbe wie `set_env` für eine einzelne Zahl. Falsch: `k` ist keine
    fn set_env_number(&mut self, k: &str, v: f32) -> Result<bool> {
        self.moods.check_env(&self.scene.env)?;
        Ok(number_of(&mut self.scene.env, k).map(|x| *x = v).is_some())
    }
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

#[cfg(test)]
mod tests {
    use super::*;

    /// Jede Zahl der Stimmung, einmal kurz und einmal über den Text
    #[test]
    fn the_short_way_knows_every_number_and_says_the_same() {
        let mut e = Env::default();
        let all = serde_json::to_value(&e).unwrap();
        for (k, v) in all.as_object().unwrap() {
            let short = plain(number_of(&mut e, k)).map(f64::from);
            assert_eq!(short, v.as_f64(), "env.{k}");
        }
        assert!(number_of(&mut e, "fogg").is_none());
    }
    #[test]
    fn setting_a_number_does_what_setting_it_through_text_does() {
        for v in [0.1, 3.0, -7.25, 1e-9, 16_777_217.0] {
            let mut short = Env::default();
            let mut all = serde_json::to_value(&short).unwrap();
            *number_of(&mut short, "fog").unwrap() = given(&Value::Number(v)).unwrap();
            all["fog"] = v.into();
            assert_eq!(short, serde_json::from_value(all).unwrap());
        }
        assert!(given(&Value::Number(f64::NAN)).is_none() && given(&Value::Boolean(true)).is_none());
    }
}
