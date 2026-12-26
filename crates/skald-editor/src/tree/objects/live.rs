use crate::{editor::Cx, inspector::objects::order, theme::icons};
use skald_core::world::{Entity, World};
use std::collections::HashSet;

pub type Made = (u32, Option<u32>);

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
pub fn last(name: &str) -> &str {
    name.rsplit('/').next().unwrap_or(name)
}
pub fn read<T>(cx: &Cx, id: u32, f: impl FnOnce(&Entity) -> T) -> Option<T> {
    let live = cx.live.as_ref()?;
    let w = live.game.world.borrow();
    w.get(id).map(f)
}
pub fn from(w: &World, id: u32) -> Option<&str> {
    let file = &w.get(id)?.origin.as_ref()?.root().file;
    file.strip_prefix("prefabs/")?.strip_suffix(".toml")
}
pub fn prefab(w: &World, id: u32) -> Option<&str> {
    let bare = w.get(id).is_some_and(|e| e.origin.is_none() && e.model.is_empty());
    let first = || w.tree.children(id).iter().find_map(|c| from(w, *c)).filter(|_| bare);
    let name = from(w, id).or_else(first)?;
    let inside = w.tree.parent(id).is_some_and(|up| prefab(w, up) == Some(name));
    (!inside).then_some(name)
}
