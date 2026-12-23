//! Was Dinge und Figuren mit der Physik können: `e:kick(…)`, `e:fall{…}`, `e:grab(…)`, `e:smash(…)`.
use super::super::{
    access::{V3, attempt, table_or, with},
    entity::{Ent, handle},
    error::{bad, err},
};
use crate::{
    scene::ColliderDesc,
    world::{FallDesc, Smash},
};
use glam::Vec3;
use mlua::{LuaSerdeExt, Table, UserDataFields, UserDataMethods, Value};
use serde::Deserialize;

#[derive(Deserialize, Default)]
#[serde(default, deny_unknown_fields)]
struct GrabOpts {
    bone: Option<String>,
    at: Option<Vec3>,
    force: Option<f32>,
}

/// `e:nature{ … }`: Was fehlt, bleibt, wie es ist
#[derive(Deserialize, Default)]
#[serde(default, deny_unknown_fields)]
struct Nature {
    gravity: Option<f32>,
    drag: Option<f32>,
    spin_drag: Option<f32>,
    lock: Option<Vec<String>>,
    center: Option<Vec3>,
    belt: Option<Vec3>,
}
impl Nature {
    fn put(self, d: &mut ColliderDesc) {
        d.gravity = self.gravity.or(d.gravity);
        d.drag = self.drag.or(d.drag);
        d.spin_drag = self.spin_drag.or(d.spin_drag);
        d.center = self.center.or(d.center);
        d.belt = self.belt.or(d.belt);
        if let Some(l) = self.lock {
            d.lock = l;
        }
    }
}

/// `e.speed`, `e.mass` und was sonst nur lose Körper haben
pub(in crate::script) fn fields<F: UserDataFields<Ent>>(f: &mut F) {
    f.add_field_method_get("speed", |lua, t| with(lua, |w| w.phys.motion(t.0).map(|m| V3(m.0))));
    f.add_field_method_get("spin", |lua, t| with(lua, |w| w.phys.motion(t.0).map(|m| V3(m.1))));
    // Setzen gibt einem losen Ding genau diesen Schwung
    f.add_field_method_set("speed", |lua, t, v: V3| {
        with(lua, |w| w.phys.motion(t.0).map_or((), |m| w.phys.impulse(t.0, v.0 - m.0, Vec3::ZERO)))
    });
    f.add_field_method_set("spin", |lua, t, v: V3| {
        with(lua, |w| w.phys.motion(t.0).map_or((), |m| w.phys.impulse(t.0, Vec3::ZERO, v.0 - m.1)))
    });
    f.add_field_method_get("mass", |lua, t| with(lua, |w| w.phys.motion(t.0).map_or(0.0, |m| m.2)));
    f.add_field_method_get("asleep", |lua, t| with(lua, |w| w.phys.motion(t.0).is_some_and(|m| m.3)));
    f.add_field_method_get("broken", |lua, t| with(lua, |w| w.wrecks.list.contains_key(&t.0)));
    // Anteil, der noch steht: 1 = ganz
    f.add_field_method_get("standing", |lua, t| with(lua, |w| w.wrecks.list.get(&t.0).map_or(1.0, |x| x.standing())));
    f.add_field_method_get("down", |lua, t| {
        with(lua, |w| w.get(t.0).and_then(|e| e.char.as_ref()).is_some_and(|c| c.is_down()))
    });
    f.add_field_method_get("holding", |lua, t| {
        with(lua, |w| w.held_by(t.0))?.map_or(Ok(Value::Nil), |i| handle(lua, i))
    });
}
pub(in crate::script) fn methods<M: UserDataMethods<Ent>>(m: &mut M) {
    super::cloth::methods(m);
    super::slide::methods(m);
    // Zerbrechen: Stoß in Ns an einer Stelle. Antwort: wie viel davon das Brechen verbraucht hat
    m.add_method("smash", |lua, t, (at, j, radius, speed): (V3, V3, Option<f32>, Option<f32>)| {
        let (radius, speed) = (radius.unwrap_or(0.0), speed.unwrap_or(0.0));
        let s = Smash { at: at.0, impulse: j.0, radius, speed, felt: None };
        with(lua, |w| w.smash(t.0, &s))
    });
    m.add_method("crumble", |lua, t, ()| with(lua, |w| w.crumble(t.0)));
    m.add_method("mend", |lua, t, ()| {
        with(lua, |w| {
            w.phys.unbend_flesh(t.0);
            w.mend(t.0)
        })
    });
    // Umfallen, sterben, geworfen werden
    m.add_method("fall", |lua, t, o: Option<Table>| {
        let d: FallDesc = table_or(lua, o)?;
        attempt(lua, |w| w.fall(t.0, &d).map_err(err))
    });
    // Treffer: Nur das Glied an dieser Stelle gibt nach
    m.add_method("strike", |lua, t, (at, j, secs): (V3, V3, Option<f32>)| {
        attempt(lua, |w| w.knock_limb(t.0, at.0, j.0, secs.unwrap_or(0.35)).map_err(err))
    });
    m.add_method("rise", |lua, t, ()| with(lua, |w| w.get_up(t.0)));
    // Ohne Zeit sofort, sonst in so vielen Sekunden weich in die laufende Bewegung
    m.add_method("stand", |lua, t, secs: Option<f32>| {
        with(lua, |w| match secs.filter(|s| *s > 0.0) {
            Some(s) => w.recover(t.0, s),
            None => w.stand(t.0),
        })
    });
    m.add_method("slack", |lua, t, (bone, share): (Option<String>, Option<f32>)| {
        attempt(lua, |w| w.slacken(t.0, bone.as_deref(), share.unwrap_or(1.0)).map_err(err))
    });
    // Etwas aus der Hand fallen lassen: Es wird ein loser Körper
    m.add_method("loosen", |lua, t, (d, mass): (Table, f32)| {
        let d: ColliderDesc = lua.from_value(Value::Table(d))?;
        attempt(lua, |w| w.loosen(t.0, d, mass).map_err(err))
    });
    // Stoß in Ns an einem Punkt der Welt
    m.add_method("kick", |lua, t, (j, at): (V3, Option<V3>)| with(lua, |w| w.phys.kick(t.0, j.0, at.map(|a| a.0))));
    // Kraft in N und Drehmoment in Nm, solange sie jedes Bild gerufen werden
    m.add_method("force", |lua, t, (f, at): (V3, Option<V3>)| {
        with(lua, |w| w.phys.kick(t.0, f.0 * w.dt, at.map(|a| a.0)))
    });
    m.add_method("torque", |lua, t, m: V3| with(lua, |w| w.phys.twist(t.0, m.0 * w.dt)));
    m.add_method("nature", |lua, t, o: Table| {
        let n: Nature = lua.from_value(Value::Table(o))?;
        attempt(lua, |w| w.change_nature(t.0, |d| n.put(d)).map_err(err))
    });
    m.add_method("grab", |lua, t, (item, o): (Ent, Option<Table>)| {
        let o: GrabOpts = table_or(lua, o)?;
        attempt(lua, |w| {
            let Some(e) = w.get(t.0) else { return Ok(()) };
            let c = e.char.as_ref();
            let bone = match &o.bone {
                Some(n) => match c.and_then(|c| c.anim.rig.bone(n)) {
                    Some(b) => Some(b),
                    None => return bad(format!("there is no bone '{n}'")),
                },
                None => None,
            };
            // Ohne Knochen: vor der Brust
            let tall = c.map_or(1.8, |c| c.desc.height);
            let chest = Vec3::new(0.0, tall * 0.62, -tall * 0.42);
            let at = o.at.unwrap_or(if bone.is_some() { Vec3::ZERO } else { chest });
            w.grab(t.0, item.0, bone, at, o.force.unwrap_or(900.0)).map_err(err)
        })
    });
    m.add_method("throw", |lua, t, v: Option<V3>| {
        with(lua, |w| w.held_by(t.0).is_some_and(|i| w.release(i, v.map(|v| v.0))))
    });
}
