use super::thing::{Thing, floats};
use crate::{
    scene::object::Place,
    world::{AttachTo, Entity, Link, World},
};
use anyhow::{Context, Result, ensure};
use glam::{Mat4, Quat, Vec3};
use serde_json::{Map, Value, json};
use std::collections::{HashMap, HashSet};

const FAR: f32 = 1e7;
const TOLD: usize = 5;

pub(super) type Entry = Map<String, Value>;

fn exact(v: &[f32]) -> Value {
    v.iter().map(|v| v.to_string().parse::<f64>().unwrap_or_default()).collect()
}
fn hold(link: &Link, by: &str) -> Value {
    let at = match link.socket {
        AttachTo::Root => json!("below"),
        AttachTo::Fixed => json!("root"),
        AttachTo::Hand(i) => json!(format!("hand{i}")),
        AttachTo::Bone(i) => json!(i),
    };
    let Place { pos, rot, scale } = link.local;
    let local =
        json!({"pos": exact(&pos.to_array()), "rot": exact(&rot.to_array()), "scale": exact(&scale.to_array())});
    json!({"by": by, "at": at, "local": local})
}
fn socket(at: &Value) -> Option<AttachTo> {
    Some(match at {
        Value::String(s) if s == "below" => AttachTo::Root,
        Value::String(s) if s == "root" => AttachTo::Fixed,
        Value::String(s) => AttachTo::Hand(s.strip_prefix("hand")?.parse().ok().filter(|i| *i < 2)?),
        n => AttachTo::Bone(n.as_u64()? as usize),
    })
}
fn local(v: &Value) -> Option<Place> {
    let (scale, rot, pos) = if v.is_array() {
        Mat4::from_cols_array(&floats::<16>(v)?).to_scale_rotation_translation()
    } else {
        let (scale, rot) = (floats::<3>(v.get("scale")?)?, floats::<4>(v.get("rot")?)?);
        (Vec3::from(scale), Quat::from_array(rot), Vec3::from(floats::<3>(v.get("pos")?)?))
    };
    let turned = rot.is_finite() && rot.length_squared() > 1e-6;
    Some(Place { pos, rot: if turned { rot.normalize() } else { Quat::IDENTITY }, scale })
}
pub(crate) fn is_sound(p: Place) -> bool {
    let near = |v: Vec3| v.is_finite() && v.abs().max_element() < FAR;
    near(p.pos) && near(p.scale) && p.rot.is_finite()
}
fn carrier(v: &Value) -> Option<&str> {
    v.get("held")?.get("by")?.as_str()
}
fn called(key: &str, v: &Value) -> String {
    let made = v.get("new");
    let word = |k: &str| made?.get(k)?.as_str().filter(|n| !n.is_empty());
    format!("'{}'", word("name").or_else(|| word("model")).unwrap_or(key))
}
fn tell(what: &str, names: &[String]) {
    if !names.is_empty() {
        let more = names.len().saturating_sub(TOLD);
        let more = if more > 0 { format!(" and {more} more") } else { String::new() };
        log::warn!("save: {what}: {}{more}", names[..names.len().min(TOLD)].join(", "));
    }
}
fn from_the_top(wants: &[(u32, Link)]) -> Vec<usize> {
    let at: HashMap<u32, usize> = wants.iter().enumerate().map(|(i, w)| (w.0, i)).collect();
    let (mut seen, mut order) = (vec![false; wants.len()], vec![]);
    for i in 0..wants.len() {
        let (mut way, mut next) = (vec![], Some(i));
        while let Some(i) = next.filter(|i| !seen[*i]) {
            seen[i] = true;
            way.push(i);
            next = wants[i].1.parent.and_then(|up| at.get(&up).copied());
        }
        order.extend(way.into_iter().rev());
    }
    order
}
pub(super) fn left_out<'a>(saved: &'a Entry, known: &HashMap<&'a str, u32>) -> HashSet<&'a str> {
    let made = |k: &str| saved.get(k).filter(|v| v.get("new").is_some());
    let mut stands: HashMap<&str, bool> = HashMap::new();
    for k in saved.keys().filter(|k| made(k).is_some()) {
        let (mut way, mut at) = (vec![], &k[..]);
        let fine = loop {
            if let Some(fine) = stands.get(at) {
                break *fine;
            }
            let Some(v) = made(at) else { break known.contains_key(at) };
            stands.insert(at, true);
            way.push(at);
            let Some(by) = carrier(v) else { break true };
            at = by;
        };
        if !fine {
            stands.extend(way.into_iter().map(|k| (k, false)));
        }
    }
    let lost: Vec<&str> = saved.keys().map(|k| &k[..]).filter(|k| stands.get(k) == Some(&false)).collect();
    let names: Vec<String> = lost.iter().map(|k| called(k, &saved[*k])).collect();
    tell("left out, because what they hung below no longer exists", &names);
    lost.into_iter().collect()
}

impl World {
    pub(crate) fn first_links(&self) -> HashMap<u32, (Link, bool)> {
        let all = self.memory.base.values().flatten().map(|b| (b.0, (b.2.link, b.2.follows)));
        all.filter(|(_, (link, _))| link.parent.is_some() || !link.active).collect()
    }
    pub(super) fn thing(&self, e: &Entity) -> Thing {
        Thing::of(e).hanging(self.tree.link(e.id), self.hung(e.id).is_some())
    }
    pub(super) fn note_link<'a>(
        &self,
        (now, was): (&Thing, &Thing),
        key: impl Fn(u32) -> Option<&'a str>,
        m: &mut Entry,
    ) {
        if now.link.active != was.link.active {
            m.insert("active".into(), json!(now.link.active));
        }
        let place = |m: &mut Entry| {
            m.insert("pos".into(), exact(&now.pos.to_array()));
            m.insert("rot".into(), exact(&now.rot.to_array()));
            m.insert("scale".into(), exact(&now.scale.to_array()));
        };
        let same = now.link.parent == was.link.parent && now.link.socket == was.link.socket;
        if now.link.parent.is_none() || same && !now.follows {
            if now.link.parent.is_none() && was.link.parent.is_some() {
                m.insert("free".into(), json!(true));
            }
            if was.follows {
                place(m);
            }
            return;
        }
        if !(same && was.follows && now.link.local == was.link.local) {
            let Some(by) = now.link.parent.and_then(key) else {
                place(m);
                if was.link.parent.is_some() {
                    m.insert("free".into(), json!(true));
                }
                return;
            };
            m.insert("held".into(), hold(&now.link, by));
        }
        if now.follows {
            ["pos", "rot", "scale"].iter().for_each(|k| drop(m.remove(*k)));
        } else {
            place(m);
        }
    }
    pub(super) fn carriers<'a>(&self, saved: &'a Entry, ids: &HashMap<String, u32>) -> HashMap<&'a str, u32> {
        let named = saved.values().flat_map(|v| [carrier(v), v.get("rides").and_then(Value::as_str)]);
        let mut all: HashMap<&str, Option<u32>> = named.flatten().map(|k| (k, ids.get(k).copied())).collect();
        if all.values().any(Option::is_none) {
            for (id, k, _) in self.memory.base.values().flatten() {
                if let Some(at) = all.get_mut(&k[..]) {
                    at.get_or_insert(*id);
                }
            }
        }
        all.into_iter().filter_map(|(k, id)| Some((k, id?))).collect()
    }
    pub(super) fn saved_links(&self, todo: &[(u32, &str, &Entry)], known: &HashMap<&str, u32>) -> Vec<(u32, Link)> {
        let (mut wants, mut alone, mut odd) = (vec![], vec![], vec![]);
        for (id, key, m) in todo {
            let Some(held) = m.get("held") else {
                if m.contains_key("free") {
                    wants.push((*id, Link::default()));
                }
                continue;
            };
            let by = held.get("by").and_then(Value::as_str);
            let there = held.get("at").and_then(socket).zip(held.get("local").and_then(local));
            match (by, there) {
                (Some(by), Some((socket, local))) => match known.get(by) {
                    Some(up) => wants.push((*id, Link { parent: Some(*up), local, socket, active: true })),
                    None => alone.push(format!("'{key}'")),
                },
                _ => odd.push(format!("'{key}'")),
            }
        }
        tell("they stay where the scene puts them, because what they hung below no longer exists", &alone);
        tell("they stay where the scene puts them, because their place in the saved game cannot be read", &odd);
        wants
    }
    pub(super) fn let_go_moved(&mut self, wants: &[(u32, Link)]) {
        for (id, link) in wants {
            if self.tree.parent(*id) != link.parent {
                self.let_go(*id);
            }
        }
    }
    pub(super) fn hang_again(&mut self, wants: &[(u32, Link)]) {
        let mut refused = vec![];
        for i in from_the_top(wants) {
            let (id, link) = wants[i];
            if let Some(up) = link.parent
                && let Err(e) = self.hang_saved(id, up, link)
            {
                refused.push(format!("{} ({e:#})", self.get(id).map_or("", |e| e.name.as_str())));
            }
        }
        tell("cannot hang where the saved game says", &refused);
    }
    fn hang_saved(&mut self, id: u32, up: u32, link: Link) -> Result<()> {
        let own = self.get(id).map(Entity::world_place).context("this object no longer exists")?;
        ensure!(is_sound(self.place_now(up).below(link.local)), "its place is not a possible one");
        self.hang_below(id, Some(up), link.local, link.socket)?;
        if self.hung(id).is_none() {
            self.place_object(id, own);
        }
        Ok(())
    }
}

#[cfg(test)]
mod tests;
