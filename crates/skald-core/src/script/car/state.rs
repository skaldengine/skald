//! Den Stand eines Autos merken und zurückholen, reparieren, Runden neu zählen.
use super::{super::access::with, CarRef, change, see, settle};
use crate::cars::{Scars, Wounds};
use mlua::{LuaSerdeExt, Table, UserDataMethods, Value};
use serde::{Deserialize, Serialize};
use skald_drive::{car::State, track::Lap};

/// Alles, was sich an einem Auto bewegt, für Geister und Netz
#[derive(Serialize, Deserialize)]
struct Moving {
    car: State,
    lap: Lap,
    damage: f32,
    #[serde(default)]
    scars: Scars,
    #[serde(default)]
    wounds: Wounds,
}
pub(super) fn methods<M: UserDataMethods<CarRef>>(m: &mut M) {
    m.add_method("repair", |lua, t, ()| {
        with(lua, |w| {
            if let Some(mut g) = w.garage.take() {
                g.repair(t.0, w);
                w.garage = Some(g);
            }
        })
    });
    m.add_method("state", |lua, t, ()| {
        let s = see(lua, t, |v| {
            let (car, lap) = (v.car.s.clone(), v.lap.clone());
            Moving { car, lap, damage: v.damage, scars: v.scars, wounds: v.wounds }
        })?;
        lua.to_value(&s)
    });
    m.add_method("restore", |lua, t, s: Table| {
        let s: Moving = lua.from_value(Value::Table(s))?;
        change(lua, t, |v| {
            let top = v.make.desc.gearbox.gears.len() as i32;
            (v.car.s, v.lap, v.damage, v.scars, v.wounds) = (s.car, s.lap, s.damage, s.scars, s.wounds);
            (v.car.s.gear, v.car.s.next) = (v.car.s.gear.clamp(-1, top), v.car.s.next.clamp(-1, top));
            v.car.mend();
        })?;
        with(lua, |w| settle(w, t.0))
    });
    // Neu gezählte Runden, für ein neues Rennen
    m.add_method("clear_laps", |lua, t, ()| change(lua, t, |v| v.lap = Lap::default()));
}
