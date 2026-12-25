//! Griffe für Gelenke und Räume: `joint:drive{…}`, `volume.wind = …`, `wagen.steer = …`.
use super::super::{
    R,
    access::{V3, attempt, table_or, with},
    entity::handle,
    error::bad,
};
use crate::{
    phys::Drive,
    scene::VolumeDesc,
    world::{Cart, World},
};
use mlua::{Lua, Table, UserData, UserDataFields, UserDataMethods};
use serde::Deserialize;

#[derive(Deserialize, Default)]
#[serde(default, deny_unknown_fields)]
struct DriveOpts {
    target: Option<f32>,
    speed: Option<f32>,
    stiffness: Option<f32>,
    damping: Option<f32>,
    force: Option<f32>,
}

#[derive(Clone, Copy)]
pub(in crate::script) struct JointU(pub u32);
impl UserData for JointU {
    fn add_fields<F: UserDataFields<Self>>(f: &mut F) {
        f.add_field_method_get("alive", |lua, t| with(lua, |w| w.phys.joint(t.0).is_some()));
        f.add_field_method_get("name", |lua, t| with(lua, |w| w.phys.joint(t.0).map(|j| j.name.clone())));
        // Zug in N
        f.add_field_method_get("force", |lua, t| with(lua, |w| w.phys.joint(t.0).map_or(0.0, |j| j.force)));
        // Winkel in Grad, bei Schiene und Seil Meter
        f.add_field_method_get("at", |lua, t| with(lua, |w| state(w, t.0).0));
        f.add_field_method_get("speed", |lua, t| with(lua, |w| state(w, t.0).1));
        f.add_field_method_set("strength", |lua, t, v: f32| with(lua, |w| w.phys.set_strength(t.0, v)));
        // Winde: wie lang Seil oder Feder jetzt sind, bei anderen Gelenken nil
        f.add_field_method_get("length", |lua, t| with(lua, |w| w.phys.joint_length(t.0)));
        f.add_field_method_set("length", |lua, t, m: f32| {
            let ok = with(lua, |w| w.phys.joint(t.0).is_none() || w.phys.set_joint_length(t.0, m))?;
            if ok { Ok(()) } else { bad("only joints of the kinds rope and spring have a length") }
        });
    }
    fn add_methods<M: UserDataMethods<Self>>(m: &mut M) {
        m.add_method("drive", |lua, t, o: Option<Table>| {
            let o: DriveOpts = table_or(lua, o)?;
            let ok = with(lua, |w| {
                let k = if w.phys.turns(t.0) { 1f32.to_radians() } else { 1.0 };
                let (target, speed) = (o.target.map(|v| v * k), o.speed.map(|v| v * k));
                let (stiffness, damping) = (o.stiffness.unwrap_or(60.0), o.damping.unwrap_or(8.0));
                let d = Drive { target, speed, stiffness, damping, force: o.force.unwrap_or(0.0) };
                w.phys.joint(t.0).is_none() || w.phys.drive(t.0, d)
            })?;
            if ok { Ok(()) } else { bad("only hinges and sliders have a motor") }
        });
        m.add_method("remove", |lua, t, ()| with(lua, |w| w.phys.unjoin(t.0)));
    }
}
fn state(w: &World, id: u32) -> (f32, f32) {
    let (a, v) = w.phys.joint_at(id).unwrap_or_default();
    if w.phys.turns(id) { (a.to_degrees(), v.to_degrees()) } else { (a, v) }
}

#[derive(Clone, Copy)]
pub(in crate::script) struct VolumeU(pub u32);
fn volume<T>(lua: &Lua, id: u32, f: impl FnOnce(&mut VolumeDesc) -> T) -> R<T> {
    attempt(lua, |w| match w.yard.volumes.iter_mut().find(|v| v.id == id) {
        Some(v) => Ok(f(&mut v.desc)),
        None => bad("this volume no longer exists"),
    })
}
impl UserData for VolumeU {
    fn add_fields<F: UserDataFields<Self>>(f: &mut F) {
        f.add_field_method_get("on", |lua, t| volume(lua, t.0, |d| d.on));
        f.add_field_method_set("on", |lua, t, v: bool| volume(lua, t.0, |d| d.on = v));
        f.add_field_method_get("pos", |lua, t| volume(lua, t.0, |d| V3(d.pos)));
        f.add_field_method_set("pos", |lua, t, v: V3| volume(lua, t.0, |d| d.pos = v.0));
        f.add_field_method_get("wind", |lua, t| volume(lua, t.0, |d| V3(d.wind)));
        f.add_field_method_set("wind", |lua, t, v: V3| volume(lua, t.0, |d| d.wind = v.0));
        f.add_field_method_set("gravity", |lua, t, v: Option<V3>| volume(lua, t.0, |d| d.gravity = v.map(|v| v.0)));
        f.add_field_method_set("pull", |lua, t, v: f32| volume(lua, t.0, |d| d.pull = v));
        f.add_field_method_set("swirl", |lua, t, v: f32| volume(lua, t.0, |d| d.swirl = v));
    }
    fn add_methods<M: UserDataMethods<Self>>(m: &mut M) {
        m.add_method("inside", |lua, t, ()| {
            let ids = with(lua, |w| w.yard.volumes.iter().find(|v| v.id == t.0).map(|v| v.inside.clone()))?;
            ids.unwrap_or_default().into_iter().map(|i| handle(lua, i)).collect::<R<Vec<_>>>()
        });
        m.add_method("remove", |lua, t, ()| with(lua, |w| w.yard.volumes.retain(|v| v.id != t.0)));
    }
}

#[derive(Clone, Copy)]
pub(in crate::script) struct VehicleU(pub u32);
fn vehicle<T>(lua: &Lua, id: u32, f: impl FnOnce(&mut Cart) -> T) -> R<T> {
    attempt(lua, |w| match w.yard.carts.iter_mut().find(|v| v.id == id) {
        Some(v) => Ok(f(v)),
        None => bad("this vehicle no longer exists"),
    })
}
impl UserData for VehicleU {
    fn add_fields<F: UserDataFields<Self>>(f: &mut F) {
        f.add_field_method_get("alive", |lua, t| with(lua, |w| w.yard.carts.iter().any(|v| v.id == t.0)));
        f.add_field_method_get("body", |lua, t| handle(lua, t.0));
        f.add_field_method_get("object", |lua, t| handle(lua, t.0));
        f.add_field_method_get("speed", |lua, t| vehicle(lua, t.0, |v| v.speed));
        f.add_field_method_get("drive", |lua, t| vehicle(lua, t.0, |v| v.pedals.drive));
        f.add_field_method_set("drive", |lua, t, x: f32| vehicle(lua, t.0, |v| v.pedals.drive = x));
        f.add_field_method_get("steer", |lua, t| vehicle(lua, t.0, |v| v.pedals.steer));
        f.add_field_method_set("steer", |lua, t, x: f32| vehicle(lua, t.0, |v| v.pedals.steer = x));
        f.add_field_method_get("brake", |lua, t| vehicle(lua, t.0, |v| v.pedals.brake));
        f.add_field_method_set("brake", |lua, t, x: f32| vehicle(lua, t.0, |v| v.pedals.brake = x));
    }
}
