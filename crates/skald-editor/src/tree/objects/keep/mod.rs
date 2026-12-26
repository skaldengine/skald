mod look;
mod lost;
mod part;

use crate::{
    editor::Cx,
    edits::objects::{add_free, run},
    toast::Tone,
};
use look::Look;
use lost::Lost;
use skald_edit::{Item, Project, ThingId, Value, json};
use std::collections::HashMap;

type Kept = Vec<(ThingId, Vec<u32>)>;

struct Keep {
    name: String,
    prefab: Option<String>,
    with: Value,
    ids: Vec<u32>,
    parts: Vec<(String, Value)>,
    gone: Vec<String>,
    below: Vec<(String, Keep)>,
}

fn part(p: &Project, copy: Item, path: &str) -> Option<Item> {
    let (all, i) = p.object_at(copy)?;
    if path.is_empty() {
        return Some(copy);
    }
    p.object_item(&all, all.at(&format!("{}/{path}", all.path(i)))?)
}
fn write(
    p: &mut Project,
    file: &str,
    parent: Option<Item>,
    keep: Keep,
    made: &mut Kept,
    lost: &mut Lost,
) -> anyhow::Result<Item> {
    let new = add_free(p, file, parent, &keep.name, keep.prefab.as_deref(), keep.with)?;
    made.push((new.thing, keep.ids));
    for (path, with) in keep.parts {
        let Some(item) = part(p, new, &path) else {
            lost.parts.insert(path);
            continue;
        };
        for (key, value) in with.as_object().into_iter().flatten() {
            p.set(item, key, value.clone())?;
        }
    }
    for (path, child) in keep.below {
        let parent = part(p, new, &path).unwrap_or(new);
        write(p, file, Some(parent), child, made, lost)?;
    }
    for path in keep.gone {
        if let Some(item) = part(p, new, &path) {
            run(p, "object.delete", &[item], json!({}))?;
        }
    }
    Ok(new)
}
pub fn keep(cx: &mut Cx, id: u32) {
    let Some(live) = cx.live.as_ref() else { return };
    let known = &cx.ed.docs.map.item;
    let (ids, names) = {
        let w = live.game.world.borrow();
        let ids = w.tree.stretch(id);
        let stays = |id: &u32| known.contains_key(id) || ids.contains(id);
        let named = w.entities.iter().filter(|e| !e.name.is_empty() && stays(&e.id));
        let names: HashMap<u32, String> = named.map(|e| (e.id, e.name.clone())).collect();
        (ids, names)
    };
    let told = match live.game.script.told(&ids, &|id| names.get(&id).cloned()) {
        Ok(told) => told,
        Err(e) => return cx.ed.toasts.add(Tone::Bad, format!("{e:#}")),
    };
    let mut look = Look::new(&cx.ed.docs.p.components, told);
    let Some(keep) = look.at(&live.game.world.borrow(), id, false) else { return };
    let mut lost = look.lost;
    let file = cx.ed.docs.main();
    let label = format!("Keep {}", if keep.name.is_empty() { "an object" } else { &keep.name });
    let mut made = vec![];
    if let Some(item) = cx.ed.edit(&label, |p| write(p, &file, None, keep, &mut made, &mut lost)) {
        cx.ed.adopt(made);
        cx.ed.select.only(item);
        if let Some(text) = lost.said() {
            cx.ed.toasts.add(Tone::Info, text);
        }
    }
}
