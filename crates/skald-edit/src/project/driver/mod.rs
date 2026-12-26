mod pair;

use super::{
    file::{Blocks, Disk, text},
    fresh,
    merge::{joined, keys},
};
use crate::{
    ThingId, json,
    text::{Block, Path},
};
use anyhow::Result;
use pair::{by_name, by_text, names, pair, renames};
use std::{
    collections::{HashMap, HashSet},
    sync::Arc,
};

#[derive(Clone, Debug, Default, PartialEq)]
pub struct Merged {
    pub text: String,
    pub conflicts: Vec<String>,
}
struct Clash {
    mine: bool,
    theirs: Option<String>,
    about: String,
}
const BOM: char = '\u{feff}';
type Clashes = HashMap<ThingId, Clash>;

pub fn merge_texts(file: &str, base: &str, ours: &str, theirs: &str) -> Result<Merged> {
    let mut next = 1;
    let bare = |text: &str| text.strip_prefix(BOM).unwrap_or(text).to_string();
    let bom = ours.starts_with(BOM);
    let mut read = |text: &str| Disk::read(file, &bare(text), || fresh(&mut next));
    let (base, ours, mut theirs) = (read(base)?.blocks, read(ours)?, read(theirs)?.blocks);
    let (crlf, mut ours) = (ours.crlf, ours.blocks);
    let is_loose = text(&ours).ends_with("\n\n");
    pair(&base, &mut ours);
    pair(&base, &mut theirs);
    let (mine, other) = (renames(&base, &ours), renames(&base, &theirs));
    follow(&mut ours, &base, &other)?;
    follow(&mut theirs, &base, &mine)?;

    let tight: HashSet<_> = close(&ours).into_iter().chain(close(&theirs)).collect();
    let mut clashes = twins(&base, &ours, &mut theirs);
    let (mut out, conflicts) = joined(file, &base, ours.clone(), &theirs);
    for c in conflicts {
        let find = |blocks: &Blocks| blocks.iter().find(|b| b.id == c.thing).cloned();
        let (mine, old, new) = (find(&out), find(&base), find(&theirs));
        let theirs_text = match (&mine, old, &new) {
            (Some(mine), Some(old), Some(new)) => Some(keys(new, &old, mine).0.to_text()),
            (None, _, Some(new)) => {
                insert(&mut out, &theirs, new);
                Some(new.to_text())
            }
            _ => None,
        };
        let about = match &c.keys[..] {
            [] => "deleted on one side and changed on the other".into(),
            keys => format!("both sides changed {}", keys.join(", ")),
        };
        clashes.insert(c.thing, Clash { mine: mine.is_some(), theirs: theirs_text, about });
    }
    orphans(&base, &ours, &theirs, &mut clashes);
    doubles(&out, &ours, &mut clashes);

    let mut text = written(&out, &clashes, &tight);
    while !is_loose && text.ends_with("\n\n") {
        text.pop();
    }
    if clashes.is_empty() {
        Disk::read(file, &text, || ThingId(u32::MAX))?;
    }
    let told = |b: &Arc<Block>| clashes.get(&b.id).map(|c| format!("{}: {}", spoken(b), c.about));
    let conflicts = out.iter().filter(|b| b.is_thing()).filter_map(told).collect();
    let text = if crlf { text.replace('\n', "\r\n") } else { text };
    Ok(Merged { text: if bom { format!("{BOM}{text}") } else { text }, conflicts })
}
fn spoken(b: &Block) -> String {
    let name = super::query::text(b, "name");
    match (name, b.key.as_str()) {
        ("", "") => "the keys at the top".into(),
        ("", key) => format!("[{key}]"),
        (name, _) => name.into(),
    }
}
fn follow(side: &mut Blocks, base: &Blocks, renamed: &[(String, String)]) -> Result<()> {
    let old: HashMap<ThingId, &str> = names(base).collect();
    let below = |name: &str, from: &str| name.strip_prefix(from).is_some_and(|rest| rest.starts_with('/'));
    let moved = |(id, name): (ThingId, &str)| {
        let (from, to) = renamed.iter().filter(|(from, _)| below(name, from)).max_by_key(|(from, _)| from.len())?;
        Some((id, format!("{to}{}", &name[from.len()..])))
    };
    let changed: Vec<(ThingId, String)> =
        names(side).filter(|(id, name)| old.get(id) != Some(name)).filter_map(moved).collect();
    for (id, name) in changed {
        let Some(b) = side.iter_mut().find(|b| b.id == id) else { continue };
        Arc::make_mut(b).set(&Path::parse("name")?, Some(&json!(name)))?;
    }
    Ok(())
}
fn close(blocks: &Blocks) -> Vec<(ThingId, ThingId)> {
    let texts: Vec<(ThingId, String)> =
        blocks.iter().map(|b| (b.id, b.to_text())).filter(|(_, t)| !t.is_empty()).collect();
    let is_tight = |a: &str, b: &str| !a.ends_with("\n\n") && !b.starts_with('\n');
    texts.windows(2).filter(|w| is_tight(&w[0].1, &w[1].1)).map(|w| (w[0].0, w[1].0)).collect()
}
fn ids(blocks: &Blocks) -> HashSet<ThingId> {
    blocks.iter().filter(|b| b.is_thing()).map(|b| b.id).collect()
}
fn twins(base: &Blocks, ours: &Blocks, theirs: &mut Blocks) -> Clashes {
    let old = ids(base);
    let is_new = |b: &Block| b.is_thing() && !old.contains(&b.id);
    let new: Vec<&Arc<Block>> = ours.iter().filter(|b| is_new(b)).collect();
    let texts: HashSet<String> = new.iter().filter_map(|b| by_text(b)).collect();
    let named: HashMap<String, ThingId> = new.iter().filter_map(|b| Some((by_name(b)?, b.id))).collect();
    let mut out = Clashes::new();
    theirs.retain(|b| {
        if !is_new(b) {
            return true;
        }
        if by_text(b).is_some_and(|t| texts.contains(&t)) {
            return false;
        }
        let Some(id) = by_name(b).and_then(|name| named.get(&name)) else { return true };
        let about = "both sides added it, but not the same".into();
        out.insert(*id, Clash { mine: true, theirs: Some(b.to_text()), about });
        false
    });
    out
}
pub(super) fn insert(out: &mut Blocks, theirs: &Blocks, b: &Arc<Block>) {
    let above = theirs.iter().take_while(|x| x.id != b.id).filter(|x| x.is_thing());
    let last = above.filter_map(|x| out.iter().position(|o| o.id == x.id)).last();
    out.insert(last.map_or(out.len(), |i| i + 1), b.clone());
}
fn orphans(base: &Blocks, ours: &Blocks, theirs: &Blocks, clashes: &mut Clashes) {
    let old: HashMap<ThingId, &str> = names(base).collect();
    for (side, other, mine) in [(ours, theirs, true), (theirs, ours, false)] {
        let (lives, has) = (ids(other), names(other).map(|n| n.1).collect::<HashSet<_>>());
        let lost: HashSet<&str> =
            old.iter().filter(|(id, name)| !lives.contains(id) && !has.contains(*name)).map(|n| *n.1).collect();
        for (id, name) in names(side).filter(|(id, name)| old.get(id) != Some(name)) {
            if name.match_indices('/').any(|(i, _)| lost.contains(&name[..i])) {
                let text = side.iter().find(|b| b.id == id && !mine).map(|b| b.to_text());
                let about = "its parent is deleted on the other side".into();
                clashes.entry(id).or_insert(Clash { mine, theirs: text, about });
            }
        }
    }
}
fn doubles(out: &Blocks, ours: &Blocks, clashes: &mut Clashes) {
    let (own, mut seen) = (ids(ours), HashSet::new());
    for (id, name) in names(out) {
        if !seen.insert(name) {
            let mine = own.contains(&id);
            let text = out.iter().find(|b| b.id == id && !mine).map(|b| b.to_text());
            clashes.entry(id).or_insert(Clash { mine, theirs: text, about: "the name exists twice".into() });
        }
    }
}
fn written(out: &Blocks, clashes: &Clashes, tight: &HashSet<(ThingId, ThingId)>) -> String {
    let part = |t: &str| Some(t.trim_matches('\n')).filter(|t| !t.is_empty()).map(|t| format!("{t}\n"));
    let (mut all, mut last) = (String::new(), None);
    for b in out {
        let text = b.to_text();
        if text.is_empty() {
            continue;
        }
        if !all.is_empty() && !all.ends_with('\n') {
            all.push('\n');
        }
        let is_tight = last.is_some_and(|l| tight.contains(&(l, b.id)));
        if !all.is_empty() && !is_tight && !all.ends_with("\n\n") && !text.starts_with('\n') {
            all.push('\n');
        }
        last = Some(b.id);
        let Some(c) = clashes.get(&b.id).filter(|_| b.is_thing()) else {
            all += &text;
            continue;
        };
        let mine = part(if c.mine { text.as_str() } else { "" }).unwrap_or_default();
        let theirs = c.theirs.as_deref().and_then(part).unwrap_or_default();
        all += &format!("<<<<<<< ours\n{mine}=======\n{theirs}>>>>>>> theirs\n\n");
    }
    all
}
