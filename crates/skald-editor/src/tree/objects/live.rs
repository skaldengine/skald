use crate::{editor::Cx, edits::objects::add_free, inspector::objects::order, pose, theme::icons};
use skald_core::{
    scene::{EntityDesc, Scale, object},
    world::{AttachTo, Entity, Link, World},
};
use skald_edit::{Item, Project, ThingId, Value, json};
use std::collections::HashSet;

pub type Made = (u32, Option<u32>);
type Kept = Vec<(ThingId, Vec<u32>)>;

struct Keep {
    name: String,
    prefab: Option<String>,
    with: Value,
    ids: Vec<u32>,
    below: Vec<Keep>,
}

pub fn list(cx: &Cx) -> Vec<Made> {
    let Some(live) = cx.live.as_ref().filter(|_| cx.ed.play.on()) else { return vec![] };
    let known = &cx.ed.docs.map.item;
    let w = live.game.world.borrow();
    let ids: Vec<u32> = w.entities.iter().map(|e| e.id).filter(|id| !known.contains_key(id)).collect();
    let made: HashSet<u32> = ids.iter().copied().collect();
    ids.into_iter().map(|id| (id, w.tree.parent(id).filter(|up| made.contains(up)))).collect()
}
pub fn title(e: &Entity) -> String {
    match (e.name.is_empty(), e.model.is_empty()) {
        (false, _) => last(&e.name).into(),
        (_, false) => format!("{} {}", e.model, e.id),
        _ => format!("object {}", e.id),
    }
}
pub fn icon(e: &Entity) -> &'static str {
    let all = [
        ("character", e.char.is_some()),
        ("light", e.light.is_some()),
        ("fire", e.fire.is_some()),
        ("effect", e.effect.is_some()),
        ("sprite", e.sprite.is_some()),
        ("model", !e.model.is_empty()),
    ];
    all.iter().find(|one| one.1).map_or(icons::CUBE_TRANSPARENT, |one| order::icon(one.0))
}
fn last(name: &str) -> &str {
    name.rsplit('/').next().unwrap_or(name)
}
pub fn read<T>(cx: &Cx, id: u32, f: impl FnOnce(&Entity) -> T) -> Option<T> {
    let live = cx.live.as_ref()?;
    let w = live.game.world.borrow();
    w.get(id).map(f)
}
fn from(w: &World, id: u32) -> Option<&str> {
    let file = &w.get(id)?.origin.as_ref()?.root().file;
    file.strip_prefix("prefabs/")?.strip_suffix(".toml")
}
fn prefab(w: &World, id: u32) -> Option<&str> {
    let bare = w.get(id).is_some_and(|e| e.origin.is_none() && e.model.is_empty());
    let first = || w.tree.children(id).iter().find_map(|c| from(w, *c)).filter(|_| bare);
    let name = from(w, id).or_else(first)?;
    let inside = w.tree.parent(id).is_some_and(|up| prefab(w, up) == Some(name));
    (!inside).then_some(name)
}
fn stands(d: &EntityDesc, with: &mut Value) {
    with["pos"] = pose::round(d.pos, 1000.0);
    let turn = d.rot.into();
    if d.quat().angle_between(glam::Quat::IDENTITY) > 2e-4 {
        with["rot"] = pose::round(turn, 100.0);
    }
    let scale = d.scale.vec();
    if !scale.abs_diff_eq(glam::Vec3::ONE, 1e-4) {
        let all = pose::round(scale, 1000.0);
        with["scale"] = if all[0] == all[1] && all[1] == all[2] { all[0].clone() } else { all };
    }
}
fn differs(w: &World, d: &EntityDesc, name: &str) -> Value {
    let root = w.scene.prefabs.get(name).and_then(|p| p.entity.first());
    let root = root.filter(|e| e.hang.as_ref().is_some_and(|h| h.is_root));
    root.map_or_else(|| json!({}), |root| Value::Object(object::changed(d, root)))
}
fn socket(w: &World, link: &Link) -> Option<String> {
    match link.socket {
        AttachTo::Hand(k) => Some(["hand_l", "hand_r"].get(k)?.to_string()),
        AttachTo::Bone(k) => w.get(link.parent?)?.char.as_ref()?.anim.rig.names.get(k).cloned(),
        _ => None,
    }
}
fn look(w: &World, id: u32, inside: bool) -> Option<Keep> {
    let mut d = w.desc_of(id)?;
    let link = w.tree.link(id);
    if inside {
        let (yaw, pitch, roll) = link.local.rot.to_euler(glam::EulerRot::YXZ);
        d.pos = link.local.pos;
        d.rot = [yaw, pitch, roll].map(f32::to_degrees);
        d.scale = Scale::Each(link.local.scale.into());
    }
    let prefab = prefab(w, id).map(String::from);
    let mut with = match &prefab {
        Some(name) => differs(w, &d, name),
        None => Value::Object(object::written(&d)),
    };
    stands(&d, &mut with);
    if let Some(socket) = socket(w, &link).filter(|_| inside) {
        with["at"] = socket.into();
    }
    if !link.active {
        with["active"] = false.into();
    }
    let part = |c: &u32| prefab.as_deref().is_some_and(|name| from(w, *c) == Some(name));
    let (mut ids, mut next) = (vec![id], 0);
    while let Some(at) = ids.get(next).copied() {
        ids.extend(w.tree.children(at).iter().filter(|c| part(c)));
        next += 1;
    }
    let below = w.tree.children(id).iter().filter(|c| !part(c)).filter_map(|c| look(w, *c, true)).collect();
    let name = last(&d.name).split('#').next().filter(|n| !n.is_empty()).or(prefab.as_deref()).unwrap_or(&d.model);
    Some(Keep { name: name.into(), prefab, with, ids, below })
}
fn write(p: &mut Project, file: &str, parent: Option<Item>, keep: Keep, made: &mut Kept) -> anyhow::Result<Item> {
    let new = add_free(p, file, parent, &keep.name, keep.prefab.as_deref(), keep.with)?;
    made.push((new.thing, keep.ids));
    for child in keep.below {
        write(p, file, Some(new), child, made)?;
    }
    Ok(new)
}
pub fn keep(cx: &mut Cx, id: u32) {
    let Some(live) = cx.live.as_ref() else { return };
    let Some(keep) = look(&live.game.world.borrow(), id, false) else { return };
    let file = cx.ed.docs.main();
    let label = format!("Keep {}", if keep.name.is_empty() { "an object" } else { &keep.name });
    let mut made = vec![];
    if let Some(item) = cx.ed.edit(&label, |p| write(p, &file, None, keep, &mut made)) {
        cx.ed.adopt(made);
        cx.ed.select.only(item);
    }
}
