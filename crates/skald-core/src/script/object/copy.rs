use super::{names::last, place::euler};
use crate::{
    cars::Vehicle,
    scene::{EntityDesc, Scale, VehicleDesc, WheelDesc, object::Place, quat_deg},
    script::{
        Ent, R,
        access::{V3, attempt, with},
        component,
        entity::handle,
        error::{bad, err},
        parts,
    },
    world::{Entity, World},
};
use anyhow::Result;
use mlua::{FromLua, Lua, LuaSerdeExt, Table, Value};
use std::{collections::HashMap, sync::Arc};

type Map = HashMap<u32, u32>;
type Told = Option<Arc<serde_json::Map<String, serde_json::Value>>>;

fn car(w: &World, c: &Vehicle) -> Option<String> {
    w.scene.fleet.iter().find(|make| Arc::ptr_eq(make.1, &c.stock)).map(|make| make.0.clone())
}
fn described(w: &World, e: &Entity) -> EntityDesc {
    let own = e.char.as_ref().map(|c| (c.name.clone(), c.desc.scale, c.desc.model == e.model));
    let (character, shrink, usual) = own.map_or((None, 1.0, false), |(name, scale, usual)| (Some(name), scale, usual));
    let mut rot = euler(e.rot);
    if let Some(c) = &e.char {
        rot[0] = c.yaw;
    }
    EntityDesc {
        name: last(&e.name).into(),
        model: if usual { String::new() } else { e.model.clone() },
        character,
        car: w.garage.as_ref().and_then(|g| g.one(e.id)).and_then(|c| car(w, c)),
        pos: e.pos,
        rot,
        scale: Scale::Each((e.scale / shrink).to_array()),
        snow: e.snow,
        glow: e.glow,
        tint: e.tint,
        dirt: e.dirt,
        dirt_color: e.dirt_color,
        paint: e.paint.as_deref().cloned().unwrap_or_default(),
        shade: e.shade.as_deref().cloned().unwrap_or_default(),
        visible: e.visible,
        wind: e.wind,
        rt: e.rt,
        rt_detail: e.rt_detail,
        shelter: e.shelter,
        far: e.far,
        collider: e.body.as_ref().map(|b| (*b.desc).clone()),
        mass: e.body.as_ref().map_or(0.0, |b| b.mass),
        falls: e.falls,
        breaks: e.breaks,
        boat: e.boat.as_deref().cloned(),
        plane: e.plane.as_ref().map(|p| (*p.desc).clone()),
        tags: e.tags.clone(),
        light: e.light.clone(),
        channels: (1..=8).filter(|k| e.channels >> (k - 1) & 1 == 1).collect(),
        mark: e.mark,
        fire: e.fire.clone(),
        mist: e.mist,
        effect: e.effect.clone().map(crate::scene::EffectRef::Full),
        climb: e.climb,
        ladder: e.ladder.clone(),
        sound: e.sound.clone(),
        rope: e.rope.as_ref().map(|r| r.desc.clone()),
        sprite: e.sprite.as_ref().map(|s| s.desc.clone()),
        body: e.body2.as_ref().map(|b| b.desc.clone()),
        parts: e.parts.as_deref().cloned().unwrap_or_default(),
        save: e.saved.is_some(),
        ..Default::default()
    }
}
fn made(w: &mut World, id: u32, root: &EntityDesc, place: Place, map: &mut Map) -> Result<Vec<(u32, Told)>> {
    let mut told = vec![];
    let from = w.get(id).map(|e| e.world_place()).unwrap_or_default();
    let all = w.tree.stretch(id);
    for old in &all {
        let Some(e) = w.get(*old) else { continue };
        let kept = e.components.clone();
        let mut d = if old == &id { root.clone() } else { described(w, e) };
        let now = if old == &id { place } else { place.below(e.world_place().seen_from(from)) };
        let shrink = e.char.as_ref().map_or(1.0, |c| c.desc.scale);
        let turned = euler(now.rot);
        (d.pos, d.scale) = (now.pos, Scale::Each((now.scale / shrink).to_array()));
        d.rot = if e.char.is_some() && old != &id { [turned[0], 0.0, 0.0] } else { turned };
        let (on, dissolve) = (e.body.as_ref().is_none_or(|b| b.on), e.dissolve);
        d.components = kept.as_deref().cloned().unwrap_or_default();
        let new = w.spawn(&d)?;
        map.insert(*old, new);
        if let Some(e) = w.get_mut(new) {
            (e.components, e.dissolve) = (None, dissolve);
        }
        told.push((new, kept));
        if !on {
            w.collider(new, false)?;
        }
        let link = w.tree.link(*old);
        if old != &id
            && let Some(up) = link.parent.and_then(|up| map.get(&up))
        {
            w.hang_below(new, Some(*up), link.local, link.socket)?;
        }
        if !link.active {
            w.activate(new, false)?;
        }
    }
    let carts = w.yard.carts.iter().filter(|c| map.contains_key(&c.id));
    let carts: Vec<(u32, VehicleDesc, Vec<u32>)> = carts.map(|c| (c.id, c.desc.clone(), c.wheels.clone())).collect();
    for (old, desc, wheels) in carts {
        let (new, own) = (map[&old], wheels.iter().all(|wheel| map.contains_key(wheel)));
        if own {
            let wheels: Vec<(u32, WheelDesc)> = wheels.iter().map(|w| map[w]).zip(desc.wheel.clone()).collect();
            w.vehicle_below(new, desc, &wheels)?;
        } else {
            w.vehicle(VehicleDesc { name: String::new(), body: format!("#{new}"), ..desc })?;
        }
    }
    Ok(told)
}

#[derive(Default)]
struct Changes {
    parent: Option<Option<u32>>,
    active: Option<bool>,
    more: Vec<(String, Value)>,
}
fn changed(lua: &Lua, t: Option<Table>, d: &mut EntityDesc, place: &mut Place) -> R<Changes> {
    let mut out = Changes::default();
    for pair in t.iter().flat_map(|t| t.pairs::<String, Value>()) {
        let (key, v) = pair?;
        match &key[..] {
            "name" => d.name = lua.unpack(v)?,
            "pos" => place.pos = V3::from_lua(v, lua)?.0,
            "rot" => {
                let one: EntityDesc = lua.from_value(Value::Table(lua.create_table_from([("rot", v)])?))?;
                place.rot = quat_deg(one.rot);
            }
            "scale" => {
                let one: EntityDesc = lua.from_value(Value::Table(lua.create_table_from([("scale", v)])?))?;
                place.scale = one.scale.vec();
            }
            "tags" => d.tags = lua.unpack(v)?,
            "visible" => d.visible = lua.unpack(v)?,
            "active" => out.active = Some(lua.unpack(v)?),
            "parent" => out.parent = Some(Some(Ent::from_lua(v, lua)?.0)),
            _ => match component::is_own(lua, &key)? {
                Ok(_) => out.more.push((key, v)),
                Err(_) => {
                    return bad(format!(
                        "copy: '{key}' is no key it takes. There are name, pos, rot, scale, parent, active, visible, \
                         tags and the components"
                    ));
                }
            },
        }
    }
    Ok(out)
}
fn own(lua: &Lua, map: &Map, root: u32, more: Vec<(String, Value)>) -> R<()> {
    let mut order: Vec<(u32, u32)> = map.iter().map(|(old, new)| (*old, *new)).collect();
    let sorted = with(lua, |w| w.in_order(&order.iter().map(|o| o.0).collect::<Vec<_>>()))?;
    order.sort_by_key(|o| sorted.iter().position(|id| *id == o.0));
    let (list, swap) = (lua.create_table()?, lua.create_table()?);
    for (old, new) in order {
        let (from, to) = (handle(lua, old)?, handle(lua, new)?);
        swap.set(&from, &to)?;
        let parts: Table = component::call(lua, "parts_of", from)?;
        list.push(lua.create_sequence_from([to, Value::Table(parts)])?)?;
    }
    component::call::<()>(lua, "copied", (list, swap, handle(lua, root)?, lua.create_table_from(more)?))
}

pub(super) fn copy(lua: &Lua, id: u32, changes: Option<Table>) -> R<Value> {
    let Some((mut d, mut place, up)) = with(lua, |w| {
        let d = described(w, w.get(id)?);
        Some((d, w.local_place(id), w.tree.parent(id)))
    })?
    else {
        return bad("copy: this object no longer exists");
    };
    let changes = changed(lua, changes, &mut d, &mut place)?;
    let parent = changes.parent.unwrap_or(up);
    let mut map = Map::new();
    let (root, told) = attempt(lua, |w| {
        let at = match parent {
            Some(up) if w.get(up).is_none() => return bad("copy: the parent no longer exists"),
            Some(up) => w.carrier(up, w.tree.link(id).socket).below(place),
            None => place,
        };
        let done = made(w, id, &d, at, &mut map).and_then(|told| {
            let root = map[&id];
            if parent.is_some() {
                w.hang_below(root, parent, place, w.tree.link(id).socket)?;
            }
            w.renew_names(root);
            if let Some(on) = changes.active {
                w.activate(root, on)?;
            }
            Ok(told)
        });
        done.map(|told| (map[&id], told)).map_err(|e| {
            for new in map.values() {
                w.remove(*new);
            }
            err(e.context(format!("copy of {}", w.said(id))))
        })
    })?;
    parts::wire(lua, None, None)?;
    with(lua, |w| {
        for (new, told) in told {
            w.get_mut(new).into_iter().for_each(|e| e.components.clone_from(&told));
        }
    })?;
    own(lua, &map, root, changes.more)?;
    handle(lua, root)
}
