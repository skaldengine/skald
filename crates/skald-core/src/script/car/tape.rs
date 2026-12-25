//! `world:record_cars`, `world:replay_cars` und `world:recorded_cars`: das Band für Wiederholungen.
use super::{
    super::{
        R,
        access::{attempt, with},
        error::bad,
    },
    settle,
};
use crate::script::{SharedNet, world::WorldU};
use mlua::{Lua, UserDataMethods};

pub(in crate::script) fn methods<M: UserDataMethods<WorldU>>(m: &mut M) {
    m.add_method("record_cars", |lua, _, seconds: Option<f32>| {
        let seconds = seconds.unwrap_or(600.0);
        stop(lua)?;
        attempt(lua, |w| {
            let Some(g) = &mut w.garage else { return bad("there are no cars in this scene") };
            g.record(if seconds.is_finite() { seconds.clamp(0.0, 3600.0) } else { 0.0 });
            Ok(())
        })
    });
    m.add_method("replay_cars", |lua, _, at: Option<f64>| {
        let Some(at) = at.filter(|t| t.is_finite()) else { return stop(lua).map(|()| None) };
        // Hier stünden die Autos dann woanders als bei allen anderen
        let shared = lua.app_data_ref::<SharedNet>().map(|n| n.clone());
        if shared.is_some_and(|n| n.borrow().online()) {
            return bad("cars cannot be replayed while others play along: leave the network game first");
        }
        attempt(lua, |w| match w.garage.as_mut().and_then(|g| g.play(at)) {
            Some(shown) => Ok(Some(shown)),
            None => bad("nothing was recorded: call world:record_cars() before the race"),
        })
    });
    m.add_method("recorded_cars", |lua, _, ()| with(lua, |w| w.garage.as_ref().and_then(|g| g.recorded()).unzip()));
}
fn stop(lua: &Lua) -> R<()> {
    with(lua, |w| {
        let back = w.garage.as_mut().map(|g| g.unplay()).unwrap_or_default();
        back.into_iter().for_each(|id| settle(w, id));
    })
}
