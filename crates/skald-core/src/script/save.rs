//! `_saves`: Spielstände schreiben, auflisten und laden. Skripte benutzen den Baustein `skald/save`, der darauf aufbaut.
use super::{
    R,
    access::{attempt, table_or, with},
    error::err,
    store::{saveable, settle},
};
use crate::{save::Head, world::Goto};
use mlua::{Lua, LuaSerdeExt, Table, Value, serde::SerializeOptions};
use serde::Deserialize;

#[derive(Deserialize, Default)]
#[serde(default, deny_unknown_fields)]
struct WriteOpts {
    name: String,
    info: serde_json::Value,
    auto: bool,
    played: f64,
    /// Bild des Augenblicks daneben ablegen
    picture: bool,
}

pub(super) fn register(lua: &Lua) -> R<()> {
    let t = lua.create_table()?;
    t.set("write", lua.create_function(write)?)?;
    t.set("list", lua.create_function(|lua, ()| with(lua, |w| lua.to_value_with(&w.saves.list(), plain()))?)?)?;
    t.set("damaged", lua.create_function(|lua, ()| with(lua, |w| w.saves.damaged()))?)?;
    t.set("failed", lua.create_function(|lua, ()| with(lua, |w| w.saves.failed()))?)?;
    t.set("delete", lua.create_function(|lua, n: String| with(lua, |w| w.saves.delete(&n)))?)?;
    t.set("picture", lua.create_function(|lua, n: String| with(lua, |w| w.saves.picture(&n).is_some()))?)?;
    t.set("forget", lua.create_function(|lua, ()| with(lua, |w| w.forget_all()))?)?;
    t.set("read", lua.create_function(read)?)?;
    // Bleibt, was in der Szene und was in ihren Zonen geschieht, wenn sie gehen?
    t.set("keeps", lua.create_function(|lua, ()| with(lua, |w| (w.keeps_scene(), w.keeps_zones())))?)?;
    t.set("load", lua.create_function(load)?)?;
    t.set("kept", lua.create_function(kept)?)?;
    t.set("keep", lua.create_function(keep)?)?;
    t.set(
        "rules",
        lua.create_function(|lua, ()| {
            let (version, slots, autos) = with(lua, |w| (w.save_info.version, w.save_info.slots, w.save_info.autos))?;
            let t = lua.create_table()?;
            for (k, v) in [("version", version), ("slots", slots), ("autos", autos)] {
                t.set(k, v)?;
            }
            Ok(t)
        })?,
    )?;
    lua.globals().set("_saves", t)
}
/// Leeres kommt als nil an
fn plain() -> SerializeOptions {
    SerializeOptions::new().serialize_none_to_null(false).serialize_unit_to_null(false)
}
/// Was der Spieler über alle Spielstände hinweg behält, nil = nichts
fn kept(lua: &Lua, key: String) -> R<Value> {
    let v = with(lua, |w| w.saves.kept(&key))?;
    // Ohne Kennzeichen für Listen, damit `table.clone` damit geht
    v.map_or(Ok(Value::Nil), |v| lua.to_value_with(&v, plain().set_array_metatable(false)))
}
fn keep(lua: &Lua, (key, v): (String, Value)) -> R<()> {
    saveable(&v, &key)?;
    let v: serde_json::Value = lua.from_value(v)?;
    with(lua, |w| w.saves.keep(&key, v))
}
fn write(lua: &Lua, (slot, o): (String, Option<Table>)) -> R<()> {
    if let Some(o) = &o {
        saveable(&o.get("info")?, "info")?;
    }
    let o: WriteOpts = table_or(lua, o)?;
    settle(lua)?;
    attempt(lua, |w| {
        w.capture();
        let picture = o.picture.then(|| format!("{slot}.png"));
        let head = Head {
            name: o.name,
            info: o.info,
            auto: o.auto,
            played: o.played,
            scene: w.scene_name.clone(),
            version: w.save_info.version,
            game_version: w.game_version.clone(),
            picture,
            ..Default::default()
        };
        w.saves.write(&slot, head, w.store.clone()).map_err(err)?;
        // Nur für den Spielstand, nicht für die laufende Szene
        w.store.remove("_here");
        w.forget_sim();
        w.forget_ground();
        if o.picture {
            w.snap = Some(slot);
        }
        Ok(())
    })
}
/// Kopf und Inhalt, um ältere Fassungen anzuheben
fn read(lua: &Lua, slot: String) -> R<(Value, Value)> {
    let (head, store) = attempt(lua, |w| w.saves.load(&slot).map_err(err))?;
    Ok((lua.to_value_with(&head, plain())?, lua.to_value(&store)?))
}
/// `store`: angehobener Inhalt, sonst der aus der Datei
fn load(lua: &Lua, (slot, store): (String, Option<Table>)) -> R<()> {
    let (head, saved) = attempt(lua, |w| w.saves.load(&slot).map_err(err))?;
    if let Some(t) = &store {
        for pair in t.pairs::<Value, Value>() {
            saveable(&pair?.1, "store")?;
        }
    }
    let store = store.map(|t| lua.from_value(Value::Table(t))).transpose()?.unwrap_or(saved);
    with(lua, |w| w.goto = Some(Goto { scene: head.scene, seam: None, store: Some(store) }))
}
