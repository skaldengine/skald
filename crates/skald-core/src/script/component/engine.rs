use crate::{
    scene::{ColliderDesc, EmitterDesc, FireDesc, VehicleDesc, WheelDesc},
    world::{Body, Entity, World},
};
use anyhow::{Context, Result, bail, ensure};
use serde::Serialize;
use serde_json::{Map, Value as Json, json};
use std::sync::Arc;

pub(super) type Values = Map<String, Json>;

const BODY: [&str; 6] = ["fast", "gravity", "drag", "spin_drag", "lock", "center"];
const KEPT: [&str; 2] = ["camera", "wheel"];

fn listed<T: Serialize>(v: &T) -> Option<Values> {
    match serde_json::to_value(v) {
        Ok(Json::Object(all)) => Some(all),
        _ => None,
    }
}
fn named(name: &str) -> Option<Values> {
    Some(Values::from_iter([("name".to_string(), name.into())]))
}
pub(super) fn kept(e: &Entity, name: &str) -> Option<Values> {
    match e.components.as_ref()?.get(name)? {
        Json::Object(values) => Some(values.clone()),
        Json::Bool(true) => Some(Values::new()),
        _ => None,
    }
}
pub(super) fn keep(w: &mut World, id: u32, name: &str, values: Option<Values>) {
    let Some(e) = w.get_mut(id) else { return };
    let mut all = e.components.as_deref().cloned().unwrap_or_default();
    match values {
        Some(values) => all.insert(name.into(), Json::Object(values)),
        None => all.remove(name),
    };
    e.components = (!all.is_empty()).then(|| Arc::new(all));
}
fn is_off(values: &Values) -> bool {
    values.get("active") == Some(&Json::Bool(false))
}

pub(super) fn read(w: &World, id: u32, name: &str) -> Option<Values> {
    let e = w.get(id)?;
    if let Some(values) = kept(e, name) {
        return Some(values);
    }
    match name {
        "model" => named(&e.model).filter(|_| !e.model.is_empty() && e.char.is_none()),
        "character" => e.char.as_ref().and_then(|c| named(&c.name)),
        "light" => e.light.as_ref().and_then(listed),
        "fire" => e.fire.as_ref().and_then(listed),
        "effect" => e.effect.as_ref().and_then(listed),
        "sprite" => e.sprite.as_ref().and_then(|s| listed(&s.desc)),
        "body2d" => e.body2.as_ref().and_then(|b| listed(&b.desc)),
        "boat" => e.boat.as_ref().and_then(|b| listed(&**b)),
        "plane" => e.plane.as_ref().and_then(|p| listed(&*p.desc)),
        "ladder" => e.ladder.as_ref().and_then(listed),
        "sound" => e.sound.as_ref().and_then(|s| listed(&**s)),
        "rope" => e.rope.as_ref().and_then(|r| listed(&r.desc)),
        "body" => {
            let b = e.body.as_ref().filter(|b| b.mass > 0.0)?;
            let mut all = listed(&*b.desc)?;
            all.retain(|key, v| BODY.contains(&&**key) && !v.is_null());
            all.insert("mass".into(), json!(b.mass));
            Some(all)
        }
        "collider" => {
            let b = e.body.as_ref().filter(|b| b.desc.shape != "none")?;
            let mut all = listed(&*b.desc)?;
            all.retain(|key, v| !BODY.contains(&&**key) && !v.is_null());
            Some(all)
        }
        _ => None,
    }
}

pub(super) fn write(w: &mut World, id: u32, name: &str, new: Values) -> Result<()> {
    let Some(e) = w.get(id) else { bail!("this object no longer exists") };
    let old = kept(e, name);
    if KEPT.contains(&name) || old.as_ref().is_some_and(is_off) {
        let mut all = old.unwrap_or_default();
        all.extend(new);
        keep(w, id, name, Some(all));
        return Ok(());
    }
    match name {
        "model" => match new.get("name").and_then(Json::as_str) {
            Some(model) => w.set_model(id, model),
            None => Ok(()),
        },
        "light" => {
            let mut all = Values::new();
            if e.light.is_none() {
                all.insert("pos".into(), json!([0, 0, 0]));
            }
            all.extend(new);
            super::super::lamp::change(w, id, Json::Object(all))
        }
        "fire" => {
            let mut all = listed(&e.fire.clone().unwrap_or_default()).unwrap_or_default();
            all.extend(new);
            let fire: FireDesc = serde_json::from_value(Json::Object(all)).context("fire")?;
            w.get_mut(id).into_iter().for_each(|e| e.fire = Some(fire.clone()));
            Ok(())
        }
        "sound" => {
            let mut all = e.sound.as_ref().and_then(|s| listed(&**s)).unwrap_or_default();
            all.extend(new);
            let sound: EmitterDesc = serde_json::from_value(Json::Object(all)).context("sound")?;
            w.get_mut(id).into_iter().for_each(|e| e.sound = Some(Box::new(sound.clone())));
            Ok(())
        }
        "body" | "collider" => solid(w, id, name, new),
        "vehicle" => motor(w, id, new),
        _ => bail!(
            "a component '{name}' cannot be added or changed while the object is there. \
             Write it into world:spawn or into the file"
        ),
    }
}
fn solid(w: &mut World, id: u32, name: &str, new: Values) -> Result<()> {
    let old = w.get(id).and_then(|e| e.body.clone());
    let had = old.as_ref().is_some_and(|b| if name == "body" { b.mass > 0.0 } else { b.desc.shape != "none" });
    let desc = old.as_ref().map(|b| (*b.desc).clone());
    let mut all = listed(&desc.unwrap_or_else(|| ColliderDesc { shape: "none".into(), ..Default::default() }))
        .unwrap_or_default();
    let mass = new.get("mass").and_then(Json::as_f64).map(|m| m as f32);
    let small = had && new.keys().all(|key| BODY[1..].contains(&&**key));
    all.extend(new.into_iter().filter(|(key, _)| key != "mass"));
    let desc: ColliderDesc = serde_json::from_value(Json::Object(all)).with_context(|| name.to_string())?;
    if small {
        return w.change_nature(id, |d| *d = desc);
    }
    let least = if name == "body" { 1.0 } else { 0.0 };
    let mass = mass.unwrap_or(old.as_ref().map_or(0.0, |b| b.mass).max(if had { 0.0 } else { least }));
    ensure!(
        name != "body" || mass > 0.0,
        "body.mass has to be more than 0. Drop the body to make the object stand still"
    );
    seat(w, id, Some((desc, mass)))
}
fn seat(w: &mut World, id: u32, now: Option<(ColliderDesc, f32)>) -> Result<()> {
    let old = w.get(id).and_then(|e| e.body.clone());
    let motion = w.phys.motion(id);
    let on = old.as_ref().is_none_or(|b| b.on);
    w.collider(id, false)?;
    let now = now.filter(|(desc, mass)| *mass > 0.0 || desc.shape != "none");
    let (at, rode) = (Default::default(), Default::default());
    let body = now.map(|(desc, mass)| Body { desc: Arc::new(desc), mass, on: false, at, rode });
    let there = body.is_some();
    w.get_mut(id).into_iter().for_each(|e| e.body.clone_from(&body));
    let done = if on && there { w.collider(id, true) } else { Ok(()) };
    if done.is_err() {
        w.get_mut(id).into_iter().for_each(|e| e.body = old.clone().map(|b| Body { on: false, ..b }));
        if on && old.is_some() {
            w.collider(id, true)?;
        }
    }
    if let Some((speed, spin, ..)) = motion {
        w.phys.impulse(id, speed, spin);
    }
    if let Some(cart) = w.yard.carts.iter().find(|c| c.id == id) {
        let scale = w.get(id).map_or(1.0, |e| e.scale.x);
        w.phys.drop_cart(id);
        w.phys.add_cart(id, &cart.desc, scale);
    }
    done?;
    w.seat_below(id)
}
fn motor(w: &mut World, id: u32, new: Values) -> Result<()> {
    if let Some(c) = w.yard.carts.iter().find(|c| c.id == id) {
        let mut all = listed(&c.desc).unwrap_or_default();
        all.extend(new);
        let desc: VehicleDesc = serde_json::from_value(Json::Object(all)).context("vehicle")?;
        let wheels: Vec<(u32, WheelDesc)> = c.wheels.iter().copied().zip(c.desc.wheel.iter().cloned()).collect();
        w.yard.carts.retain(|c| c.id != id);
        w.phys.drop_cart(id);
        return w.vehicle_below(id, desc, &wheels);
    }
    let desc: VehicleDesc = serde_json::from_value(Json::Object(new)).context("vehicle")?;
    let mut wheels = vec![];
    for wheel in w.tree.stretch(id) {
        let Some(mut values) = w.get(wheel).and_then(|e| kept(e, "wheel")) else { continue };
        values.remove("active");
        wheels.push((wheel, serde_json::from_value(Json::Object(values)).context("wheel")?));
    }
    ensure!(!wheels.is_empty(), "a vehicle needs objects with the component 'wheel' below it, there is none");
    w.vehicle_below(id, desc, &wheels)
}

pub(super) fn has(w: &World, id: u32, name: &str) -> bool {
    match name {
        "vehicle" => w.yard.carts.iter().any(|c| c.id == id),
        _ => read(w, id, name).is_some(),
    }
}
pub(super) fn take(w: &mut World, id: u32, name: &str) -> Result<bool> {
    if !has(w, id, name) {
        return Ok(false);
    }
    keep(w, id, name, None);
    let Some(e) = w.get_mut(id) else { return Ok(false) };
    match name {
        "model" => e.model.clear(),
        "light" => e.light = None,
        "fire" => e.fire = None,
        "sound" => e.sound = None,
        "body" | "collider" => {
            if let Some(b) = e.body.clone() {
                let shape = if name == "collider" { "none".to_string() } else { b.desc.shape.clone() };
                let mass = if name == "body" { 0.0 } else { b.mass };
                seat(w, id, Some((ColliderDesc { shape, ..(*b.desc).clone() }, mass)))?;
            }
        }
        "vehicle" => {
            w.yard.carts.retain(|c| c.id != id);
            w.phys.drop_cart(id);
        }
        _ if KEPT.contains(&name) => {}
        _ => bail!(
            "the component '{name}' cannot be taken away. Remove the object or switch it off with e.active = false"
        ),
    }
    Ok(true)
}
pub(super) fn switch(w: &mut World, id: u32, name: &str, on: bool) -> Result<()> {
    let Some(mut values) = read(w, id, name) else { return Ok(()) };
    if is_off(&values) != on {
        return Ok(());
    }
    if KEPT.contains(&name) {
        values.insert("active".into(), on.into());
        keep(w, id, name, Some(values));
        return Ok(());
    }
    if on {
        keep(w, id, name, None);
        values.remove("active");
        return write(w, id, name, values);
    }
    take(w, id, name)?;
    values.insert("active".into(), false.into());
    keep(w, id, name, Some(values));
    Ok(())
}
