//! `e:view{ pos = …, fov = 50 }`: ein Ding vor das Auge halten. `e.unseen`: nur noch Schatten und Spiegelbild.
use super::{
    R,
    access::{V3, attempt, with},
    camera::view_number,
    entity::{Ent, field},
    error::bad,
};
use crate::{scene::quat_deg, world::Held};
use glam::{Quat, Vec3};
use mlua::{Table, UserDataFields, UserDataMethods, Value};

pub(super) fn fields<F: UserDataFields<Ent>>(f: &mut F) {
    let put = |e: &mut crate::world::Entity, v: bool| -> R<()> {
        e.unseen = v;
        Ok(())
    };
    field(f, "unseen", |e| Ok(e.unseen), put);
}
pub(super) fn methods<M: UserDataMethods<Ent>>(m: &mut M) {
    m.add_method("view", |lua, t, o: Option<Table>| {
        let Some(o) = o else {
            return with(lua, |w| w.get_mut(t.0).map_or((), |e| e.held = None));
        };
        for p in o.pairs::<String, Value>() {
            let k = p?.0;
            if !["pos", "rot", "fov", "on", "view"].contains(&k.as_str()) {
                return bad(format!("e:view: unknown key '{k}'. Allowed: pos, rot, fov, on, view"));
            }
        }
        let at = |k: &str| Ok::<_, mlua::Error>(o.get::<Option<V3>>(k)?.map_or(Vec3::ZERO, |v| v.0));
        // Neigen, drehen, rollen in Grad: um x, y, z
        let (pos, rot, fov, on) = (at("pos")?, at("rot")?, o.get::<Option<f32>>("fov")?, o.get::<Option<Ent>>("on")?);
        let (id, on, view) = (t.0, on.map(|e| e.0), o.get::<Option<usize>>("view")?);
        attempt(lua, |w| {
            if on.is_some_and(|i| i == id || w.get(i).is_none_or(|p| p.held.is_none())) {
                return bad("e:view: `on` has to be another entity that is in front of the eye itself");
            }
            // Was auf etwas anderem liegt, ist vor demselben Auge
            let base = on.and_then(|i| w.get(i)).and_then(|p| p.held).map(|h| h.view);
            let view = base.map_or_else(|| view.map(|n| view_number(w, Some(n))).transpose(), |v| Ok(Some(v)))?;
            let Some(e) = w.get_mut(id) else { return Ok(()) };
            if e.char.is_some() {
                return bad("e:view: characters cannot be held in front of the eye, only things with a model");
            }
            let new = e.held.is_none();
            let was = e.held.unwrap_or(Held { pos, rot: Quat::IDENTITY, scale: e.scale, fov: 50.0, on, view: 0 });
            let (fov, view) = (fov.unwrap_or(was.fov), view.unwrap_or(was.view));
            e.held = Some(Held { rot: quat_deg([rot.y, rot.x, rot.z]), pos, fov, on, view, ..was });
            e.rt = false;
            w.let_go(id);
            if new {
                w.fresh_held(id);
            }
            Ok(())
        })
    });
    m.add_method("spot", |lua, t, p: Option<V3>| {
        with(lua, |w| w.get(t.0).map(|e| V3(w.spot(e, p.map_or(Vec3::ZERO, |p| p.0)))))
    });
}
