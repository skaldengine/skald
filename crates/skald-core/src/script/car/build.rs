//! Werkstatt: ein Auto umbauen, vorher ausrechnen, was es bringt, und nachsehen, was gerade eingestellt ist. Dazu, wie
//! sehr man Schäden beim Fahren spürt.
use super::{
    super::{R, access::attempt, error::bad},
    CarRef, change, info, see, unit, value,
};
use crate::cars::Make;
use mlua::{Lua, LuaSerdeExt, Table, UserDataFields, UserDataMethods, Value};
use skald_drive::{Rating, desc::Tune};

/// `{ set = …, scale = …, add = … }`, eine Liste davon, oder nichts für ein Auto aus der Fabrik
fn tunes(lua: &Lua, t: Option<Table>) -> R<Vec<Tune>> {
    let Some(t) = t else { return Ok(vec![]) };
    if t.raw_len() == 0 && !t.is_empty() {
        return Ok(vec![lua.from_value(Value::Table(t))?]);
    }
    t.sequence_values::<Table>().map(|t| lua.from_value(Value::Table(t?))).collect()
}
fn told(lua: &Lua, r: &Rating) -> R<Value> {
    lua.to_value(r)
}
/// Was ein Auto dieser Bauart mit diesen Teilen könnte
pub fn rate(lua: &Lua, name: &str, t: Option<Table>) -> R<Value> {
    let all = tunes(lua, t)?;
    let make = attempt(lua, |w| match w.scene.fleet.get(name) {
        Some(m) => Ok(m.clone()),
        None => bad(format!("car '{name}' is not loaded. Add it to preload of the scene or of game.toml")),
    })?;
    told(lua, &rating(&make, &all)?)
}
fn rating(make: &Make, all: &[Tune]) -> R<Rating> {
    match make.tuned(all) {
        Ok(m) => Ok(Rating::of(&m.desc, &m.tyres)),
        Err(e) => bad(format!("{e:#}")),
    }
}
pub(super) fn fields<F: UserDataFields<CarRef>>(f: &mut F) {
    // Wie sehr man Schäden beim Fahren spürt
    value(f, "frail", |v| v.frail, |v, x| v.frail = unit(x));
    info(f, "built", |v| !v.tunes.is_empty());
    f.add_field_method_get("wounds", |lua, t| {
        let (w, h) = see(lua, t, |v| (v.wounds, v.car.hurt))?;
        let o = lua.create_table()?;
        for (name, x) in ["front", "rear", "left", "right"].into_iter().zip(w.sides) {
            o.set(name, x)?;
        }
        o.set("bent", w.bent)?;
        o.set("power", h.power)?;
        o.set("drag", h.drag)?;
        o.set("pull", h.pull.to_degrees())?;
        Ok(o)
    });
}
pub(super) fn methods<M: UserDataMethods<CarRef>>(m: &mut M) {
    m.add_method("rebuild", |lua, t, all: Option<Table>| {
        let all = tunes(lua, all)?;
        attempt(lua, |w| w.rebuild_car(t.0, all).or_else(|e| bad(format!("car:rebuild: {e:#}"))))
    });
    // Ohne Angabe: wie es dasteht, mit den Reifen, die darauf sind
    m.add_method("rating", |lua, t, all: Option<Table>| {
        if let Some(all) = all {
            let all = tunes(lua, Some(all))?;
            let make = see(lua, t, |v| v.stock.clone())?;
            return told(lua, &rating(&make, &all)?);
        }
        let r = see(lua, t, |v| Rating::of(&v.make.desc, &v.car.tyres.each_ref().map(|t| t.desc.clone())))?;
        told(lua, &r)
    });
    // Ein Wert aus der Datei des Autos, so wie er jetzt gilt, oder wie er ab Werk war
    m.add_method("spec", |lua, t, (path, stock): (String, Option<bool>)| {
        let desc = see(lua, t, |v| if stock == Some(true) { v.stock.desc.clone() } else { v.make.desc.clone() })?;
        match desc.value(&path) {
            Ok(v) => lua.to_value(&v),
            Err(e) => bad(format!("car:spec: {e:#}")),
        }
    });
    m.add_method("mend", |lua, t, share: Option<f32>| {
        change(lua, t, |v| {
            let share = unit(share.unwrap_or(1.0));
            v.damage *= 1.0 - share;
            v.wounds.mend(share);
        })
    });
}
