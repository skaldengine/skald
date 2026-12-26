use super::{addressed, found, run, title, tops};
use crate::{
    action::Action,
    editor::{Cx, Editor},
    theme::icons,
};
use anyhow::{Context, Result, ensure};
use skald_edit::{Item, Project, Value, actions::Args, json};
use std::collections::HashSet;

pub const MAKE: &[Action] = &[
    Action::new("make.empty", "Empty object", "Ctrl+Shift+N", |cx| make(cx, false))
        .icon(icons::CUBE_TRANSPARENT)
        .menu("Create")
        .when(|cx| takes_objects(cx.ed)),
    Action::new("make.child", "Empty child", "Alt+Shift+N", |cx| make(cx, true))
        .icon(icons::TREE_STRUCTURE)
        .menu("Create")
        .when(|cx| one(cx.ed).is_some()),
];

pub fn takes_objects(ed: &Editor) -> bool {
    ed.docs.p.objects(&ed.stage_file()).is_some_and(|all| !all.is_old())
}
fn one(ed: &Editor) -> Option<Item> {
    ed.select.primary().filter(|i| super::is_object(&ed.docs.p, *i))
}
pub fn named(p: &mut Project, item: Item) -> Result<(String, String)> {
    let (file, words) = addressed(p, &[item])?;
    let (all, i) = p.object_at(item).context("the object does not exist any more")?;
    if all.is_named(i) {
        return Ok((file, words.into_iter().next().unwrap_or_default()));
    }
    let stem = all.name(i).split('#').next().unwrap_or("object").to_string();
    let front = all.path(i).rsplit_once('/').map(|(front, _)| format!("{front}/")).unwrap_or_default();
    let mut names = std::iter::once(stem.clone()).chain((2..).map(|n| format!("{stem}_{n}")));
    let free = names.find(|n| all.at(&format!("{front}{n}")).is_none()).unwrap_or(stem);
    let answer = run(p, "object.rename", &[item], json!({ "name": free }))?;
    let path = answer.more.get("path").and_then(Value::as_str).context("the object has no name")?;
    Ok((file, path.into()))
}
pub fn add(p: &mut Project, file: &str, parent: Option<Item>, more: Value) -> Result<Item> {
    let mut args = Args::from(more);
    args.0.insert("scene".into(), file.into());
    if let Some(parent) = parent {
        let (_, path) = named(p, parent)?;
        args.0.insert("parent".into(), path.into());
    }
    let answer = p.act("object.add", &args)?;
    found(p, file, &answer).first().copied().context("the new object cannot be found")
}
pub fn add_free(
    p: &mut Project,
    file: &str,
    parent: Option<Item>,
    stem: &str,
    prefab: Option<&str>,
    with: Value,
) -> Result<Item> {
    let name = free(p, file, parent, if stem.is_empty() { "object" } else { stem });
    let mut more = json!({ "name": name, "with": with });
    if let Some(prefab) = prefab {
        more["prefab"] = prefab.into();
    }
    add(p, file, parent, more)
}
fn make(cx: &mut Cx, child: bool) {
    let file = cx.ed.stage_file();
    let parent = one(cx.ed).filter(|_| child);
    let mut more = json!({ "name": free(&cx.ed.docs.p, &file, parent, "object") });
    if parent.is_none() {
        more["with"] = json!({ "pos": crate::pose::round(crate::viewport::ahead(cx), 100.0) });
    }
    if let Some(new) = cx.ed.edit("", |p| add(p, &file, parent, more)) {
        cx.ed.select.only(new);
    }
}
pub(super) fn free(p: &Project, file: &str, parent: Option<Item>, stem: &str) -> String {
    let front = parent.and_then(|i| p.object_at(i)).filter(|(all, i)| !all.is_root(*i));
    let front = front.map(|(all, i)| format!("{}/", all.path(i))).unwrap_or_default();
    let all = p.objects(file);
    let taken = |n: &String| all.as_ref().is_some_and(|all| all.at(&format!("{front}{n}")).is_some());
    let mut names = std::iter::once(stem.to_string()).chain((2..).map(|n| format!("{stem}_{n}")));
    names.find(|n| !taken(n)).unwrap_or_else(|| stem.into())
}
pub fn twice(ed: &mut Editor) {
    let items = tops(&ed.docs.p, ed.select.items());
    ed.act_select("object.copy", &items, json!({}));
}
pub fn delete(ed: &mut Editor) {
    let items = tops(&ed.docs.p, ed.select.items());
    if ed.act_on("object.delete", &items, json!({})).is_some() {
        ed.select.clear();
    }
}
pub fn rename(ed: &mut Editor, name: &str) {
    let Some(item) = one(ed) else { return };
    ed.act_select("object.rename", &[item], json!({ "name": name.trim() }));
}
pub fn group(ed: &mut Editor) {
    let items = tops(&ed.docs.p, ed.select.items());
    let file = ed.stage_file();
    let parent = items.first().and_then(|i| {
        let (all, i) = ed.docs.p.object_at(*i)?;
        ed.docs.p.object_item(&all, all.parent(i)?)
    });
    let name = free(&ed.docs.p, &file, parent, "group");
    ed.act_select("object.group", &items, json!({ "name": name }));
}
pub fn prefab(ed: &mut Editor, name: &str) {
    let items = tops(&ed.docs.p, ed.select.items());
    ed.act_select("prefab.make", &items, json!({ "name": name.trim() }));
}
pub fn unpack(ed: &mut Editor) {
    let items = tops(&ed.docs.p, ed.select.items());
    let file = ed.stage_file();
    let done = ed.edit("", |p| {
        let mut new = vec![];
        for item in items {
            let (all, i) = p.object_at(item).context("the object does not exist any more")?;
            ensure!(all.prefab(i).is_some(), "'{}' is not made from a prefab", title(&all, i));
            let answer = run(p, "prefab.unpack", &[item], json!({}))?;
            new.extend(found(p, &file, &answer));
        }
        Ok(new)
    });
    if let Some(new) = done.filter(|new| !new.is_empty()) {
        ed.select.set(new);
    }
}
pub fn own_name(ed: &Editor) -> Option<String> {
    let (all, i) = ed.docs.p.object_at(one(ed)?)?;
    Some(if all.is_named(i) { all.name(i).into() } else { String::new() })
}
pub fn is_copy(ed: &Editor) -> bool {
    let of = |i: &Item| ed.docs.p.object_at(*i).is_some_and(|(all, i)| all.prefab(i).is_some() && !all.is_root(i));
    ed.select.items().iter().any(of)
}
pub fn select_all(ed: &mut Editor) {
    let p = &ed.docs.p;
    let Some(all) = p.objects(&ed.stage_file()) else { return };
    let items = all.top().iter().filter_map(|i| p.object_item(&all, *i));
    let free: Vec<Item> = items.filter(|i| !ed.select.is_locked(*i)).collect();
    ed.select.set(free);
}
pub fn others(ed: &Editor) -> HashSet<Item> {
    let p = &ed.docs.p;
    let Some(all) = p.objects(&ed.stage_file()) else { return HashSet::new() };
    let mut kept: HashSet<usize> = HashSet::new();
    let mut open: Vec<usize> = ed.select.items().iter().filter_map(|i| Some(p.object_at(*i)?.1)).collect();
    for i in open.clone() {
        kept.extend(std::iter::successors(Some(i), |i| all.parent(*i)));
    }
    while let Some(i) = open.pop() {
        kept.insert(i);
        open.extend(all.below(i));
    }
    let above = |i: usize| all.parent(i).is_none_or(|up| kept.contains(&up) || all.is_root(up));
    let rest = (0..all.len()).filter(|i| !kept.contains(i) && !all.is_root(*i) && above(*i));
    rest.filter_map(|i| p.object_item(&all, i)).collect()
}
