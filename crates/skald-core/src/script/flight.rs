//! Fliegen im Skript: `e:fly{ throttle = 1, pitch = 0.2 }`, abgelesen wird mit `e.flight`.
use super::{
    R,
    access::{attempt, table_or, with},
    entity::Ent,
    error::bad,
};
use mlua::{Table, UserDataFields, UserDataMethods};
use serde::Deserialize;

/// Was fehlt, bleibt, wie es war
#[derive(Default, Deserialize)]
#[serde(default, deny_unknown_fields)]
struct Want {
    throttle: Option<f32>,
    pitch: Option<f32>,
    roll: Option<f32>,
    yaw: Option<f32>,
    flaps: Option<f32>,
}

pub(super) fn fields<F: UserDataFields<Ent>>(f: &mut F) {
    f.add_field_method_get("flight", |lua, t| -> R<Option<Table>> {
        let read = |w: &mut crate::world::World| w.get(t.0)?.plane.as_ref().map(|f| (f.now, f.stick, f.thrust));
        let Some((now, stick, thrust)) = with(lua, read)? else { return Ok(None) };
        let o = lua.create_table_with_capacity(0, 8)?;
        (o.set("speed", now.speed)?, o.set("angle", now.angle)?, o.set("load", now.load)?);
        (o.set("stalled", now.stalled)?, o.set("grounded", now.grounded)?);
        (o.set("throttle", stick.throttle)?, o.set("thrust", thrust)?, o.set("flaps", stick.flaps)?);
        Ok(Some(o))
    });
}
pub(super) fn methods<M: UserDataMethods<Ent>>(m: &mut M) {
    m.add_method("fly", |lua, t, o: Option<Table>| {
        let o: Want = table_or(lua, o)?;
        attempt(lua, |w| {
            let Some(f) = w.get_mut(t.0).and_then(|e| e.plane.as_mut()) else {
                return bad("this entity has no plane = { … } in the scene");
            };
            let s = &mut f.stick;
            let list = [
                (&mut s.throttle, o.throttle, -0.3),
                (&mut s.pitch, o.pitch, -1.0),
                (&mut s.roll, o.roll, -1.0),
                (&mut s.yaw, o.yaw, -1.0),
                (&mut s.flaps, o.flaps, 0.0),
            ];
            for (to, want, low) in list {
                if let Some(x) = want {
                    *to = if x.is_finite() { x.clamp(low, 1.0) } else { 0.0 };
                }
            }
            Ok(())
        })
    });
}
