use super::{commands::named, tops};
use crate::{editor::Editor, toast::Tone};
use anyhow::{Context, Result};
use skald_edit::{Item, Project, ThingId};

pub fn copy(ed: &mut Editor, part: fn(&str) -> &str) -> bool {
    let items = tops(&ed.docs.p, ed.select.items());
    let mut text = String::new();
    let mut left = 0;
    for item in &items {
        match source(&ed.docs.p, *item, part) {
            Some(one) => text += &one,
            None => left += 1,
        }
    }
    if left > 0 {
        let more = "Parts of a prefab are not copied by themselves. Copy the whole object, or open the prefab first";
        ed.toasts.add(Tone::Info, more);
    }
    if text.is_empty() {
        return false;
    }
    ed.clip = text;
    ed.clip_at = ed.look.frame;
    ed.copied = Some(ed.clip.clone());
    ed.toasts.add(Tone::Info, format!("Copied {}", crate::edits::count(items.len() - left)));
    left == 0
}
fn source(p: &Project, item: Item, part: fn(&str) -> &str) -> Option<String> {
    let (all, i) = p.object_at(item)?;
    let first = all.own(i).filter(|_| !all.is_root(i))?;
    let mut ids = vec![first];
    let mut open: Vec<usize> = all.below(i).iter().rev().copied().collect();
    while let Some(at) = open.pop() {
        ids.extend(all.own(at));
        open.extend(all.below(at).iter().rev());
    }
    let texts = ids.into_iter().filter_map(|id| p.source(id)).map(|t| format!("{}\n\n", part(&t).trim()));
    Some(texts.collect())
}
pub fn is_objects(text: &str) -> bool {
    text.lines().any(|l| l.trim() == "[[object]]")
}
pub fn paste_below(ed: &mut Editor, parent: Item) {
    let (file, parts) = (ed.stage_file(), crate::edits::clip::pieces(&ed.clip));
    let new = ed.edit("Paste as child", |p| {
        named(p, parent)?;
        put(p, &file, &parts, Some(parent))
    });
    if let Some(new) = new.filter(|new| !new.is_empty()) {
        ed.select.set(new);
    }
}
pub fn paste(ed: &mut Editor) -> bool {
    let file = ed.stage_file();
    if !is_objects(&ed.clip) || !super::commands::takes_objects(ed) {
        return false;
    }
    let parts = crate::edits::clip::pieces(&ed.clip);
    let new = ed.edit("Paste", |p| put(p, &file, &parts, None));
    if let Some(new) = new {
        ed.select.set(new);
    }
    true
}
fn beneath(p: &Project, parent: Item) -> Option<(String, ThingId)> {
    let (all, i) = p.object_at(parent)?;
    let front = if all.is_root(i) { String::new() } else { format!("{}/", all.path(i)) };
    let last = (0..all.len()).filter(|k| *k == i || all.is_below(*k, i)).filter_map(|k| all.own(k)).last();
    Some((front, last.unwrap_or(parent.thing)))
}
fn put(p: &mut Project, file: &str, parts: &[String], parent: Option<Item>) -> Result<Vec<Item>> {
    let mut heads: Vec<ThingId> = vec![];
    let mut heading: Option<(String, String)> = None;
    let above = parent.map(|i| beneath(p, i).context("the object does not exist any more")).transpose()?;
    let last = || p.objects(file).and_then(|all| all.top().iter().rev().find_map(|i| all.own(*i)));
    let mut last = above.as_ref().map(|a| a.1).or_else(last);
    for text in parts {
        let id = p.insert(file, last, text)?;
        last = Some(id);
        let name = p.get(id, "name").and_then(|n| n.as_str().map(String::from)).unwrap_or_default();
        let below = heading.as_ref().and_then(|(old, new)| {
            let rest = name.strip_prefix(old.as_str())?.strip_prefix('/')?;
            Some(format!("{new}/{rest}"))
        });
        let new = match below {
            Some(new) => new,
            None => {
                let word = name.rsplit('/').next().filter(|w| !w.is_empty()).unwrap_or("object");
                let new = match &above {
                    Some((front, _)) => free(p, file, &format!("{front}{word}"), id)?,
                    None if name.is_empty() => String::new(),
                    None => free(p, file, &name, id)?,
                };
                heading = Some((name.clone(), new.clone())).filter(|h| !h.0.is_empty());
                heads.push(id);
                new
            }
        };
        if new != name {
            p.set(id, "name", new.into())?;
        }
    }
    let all = p.objects(file).context("there is no scene to paste into")?;
    Ok(heads.into_iter().filter(|id| all.find(*id, "").is_some()).map(Item::from).collect())
}
fn free(p: &Project, file: &str, name: &str, but: ThingId) -> Result<String> {
    let all = p.objects(file).context("there is no scene to paste into")?;
    let (front, last) = name.rsplit_once('/').unwrap_or(("", name));
    let front = Some(front).filter(|f| !f.is_empty() && all.at(f).is_some_and(|i| all.own(i) != Some(but)));
    let front = front.map(|f| format!("{f}/")).unwrap_or_default();
    let stem = last.trim_end_matches(|c: char| c.is_ascii_digit()).trim_end_matches('_');
    let stem = if stem.is_empty() { last } else { stem };
    let taken = |n: &String| all.at(n).is_some_and(|i| all.own(i) != Some(but));
    let taken_twice = |n: &String| p.list(file).iter().any(|i| i.id != but && i.name == *n);
    let mut names = std::iter::once(format!("{front}{last}")).chain((2..).map(|n| format!("{front}{stem}_{n}")));
    names.find(|n| !taken(n) && !taken_twice(n)).context("no name is free")
}
