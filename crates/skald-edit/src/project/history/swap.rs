use super::{
    super::{driver::insert, file::Blocks, merge::joined, query},
    Diff, Step,
};
use crate::{
    ThingId,
    text::{Block, Path},
};
use std::{
    collections::{BTreeMap, HashSet},
    sync::Arc,
};

pub(super) type State = BTreeMap<String, Blocks>;

#[derive(Clone, Debug, PartialEq)]
pub(super) struct Hit {
    pub thing: ThingId,
    pub name: String,
    pub key: String,
}
pub(super) struct Swapped {
    pub first: Step,
    pub then: Step,
    pub hits: Vec<Hit>,
}
pub(super) struct Woven {
    pub blocks: Blocks,
    pub hits: Vec<Hit>,
}

impl Diff {
    pub(super) fn between(file: &str, old: Option<Blocks>, new: Option<Blocks>) -> Option<Self> {
        let (was, is) = (old.is_some(), new.is_some());
        let (mut old, mut new) = (old.unwrap_or_default(), new.unwrap_or_default());
        let at = old.iter().zip(&new).take_while(|(a, b)| Arc::ptr_eq(a, b)).count();
        let tail = old[at..].iter().rev().zip(new[at..].iter().rev()).take_while(|(a, b)| Arc::ptr_eq(a, b)).count();
        old = old[at..old.len() - tail].to_vec();
        new = new[at..new.len() - tail].to_vec();
        let changes = !old.is_empty() || !new.is_empty() || was != is;
        changes.then(|| Self { file: file.into(), at, old, new, was, is })
    }
    pub(super) fn turn(&self, blocks: &mut Blocks, forward: bool) {
        let (from, to) = if forward { (&self.old, &self.new) } else { (&self.new, &self.old) };
        blocks.splice(self.at..self.at + from.len(), to.iter().cloned());
    }
    pub(super) fn stays(&self) -> bool {
        self.was && self.is
    }
}
impl Step {
    pub(super) fn on(&self, file: &str) -> Option<&Diff> {
        self.diffs.iter().find(|d| d.file == file)
    }
    pub(super) fn turn(&self, at: &mut State, forward: bool) {
        for (file, blocks) in at {
            if let Some(d) = self.on(file) {
                d.turn(blocks, forward);
            }
        }
    }
    pub(super) fn shares_whole_files(&self, other: &Self) -> bool {
        self.diffs.iter().any(|d| other.on(&d.file).is_some_and(|o| !d.stays() || !o.stays()))
    }
    pub(super) fn with(&self, diffs: Vec<Diff>) -> Self {
        Self { diffs, ..self.clone() }
    }
}

pub(super) fn swap(x: &Step, y: &Step, after_x: &State, over: bool) -> Option<Swapped> {
    if x.shares_whole_files(y) {
        return None;
    }
    let (mut first, mut then, mut hits) = (vec![], vec![], vec![]);
    for d in &y.diffs {
        let Some(own) = x.on(&d.file) else {
            first.push(d.clone());
            continue;
        };
        let between = after_x.get(&d.file)?;
        let (mut start, mut end) = (between.clone(), between.clone());
        own.turn(&mut start, false);
        d.turn(&mut end, true);
        let woven = weave(&d.file, between, &end, &start, over)?;
        first.extend(Diff::between(&d.file, Some(start), Some(woven.blocks.clone())));
        then.extend(Diff::between(&d.file, Some(woven.blocks), Some(end)));
        hits.extend(woven.hits);
    }
    then.extend(x.diffs.iter().filter(|d| y.on(&d.file).is_none()).cloned());
    Some(Swapped { first: y.with(first), then: x.with(then), hits })
}
pub(super) fn weave(file: &str, base: &Blocks, mine: &Blocks, theirs: &Blocks, over: bool) -> Option<Woven> {
    if base.is_empty() || mine.is_empty() || theirs.is_empty() || !keeps_order(base, theirs) {
        return None;
    }
    let (mut blocks, clashes) = joined(file, base, mine.clone(), theirs);
    let mut hits = vec![];
    for c in clashes {
        let find = |all: &Blocks| all.iter().find(|b| b.id == c.thing && b.is_thing()).cloned();
        let block = find(base)?;
        let name = Some(query::text(&block, "name")).filter(|n| !n.is_empty()).unwrap_or(&block.key).to_string();
        let keys = if c.keys.is_empty() { vec![String::new()] } else { c.keys.clone() };
        hits.extend(keys.into_iter().map(|key| Hit { thing: c.thing, name: name.clone(), key }));
        if over {
            force(&mut blocks, theirs, c.thing, &c.keys);
        }
    }
    Some(Woven { blocks, hits })
}
fn keeps_order(a: &Blocks, b: &Blocks) -> bool {
    let ids = |all: &Blocks| all.iter().filter(|b| b.is_thing()).map(|b| b.id).collect::<Vec<_>>();
    let (a, b) = (ids(a), ids(b));
    let (in_a, in_b): (HashSet<ThingId>, HashSet<ThingId>) = (a.iter().copied().collect(), b.iter().copied().collect());
    a.iter().filter(|id| in_b.contains(*id)).eq(b.iter().filter(|id| in_a.contains(*id)))
}
fn force(out: &mut Blocks, theirs: &Blocks, thing: ThingId, keys: &[String]) {
    let place = out.iter().position(|b| b.id == thing && b.is_thing());
    let want = theirs.iter().find(|b| b.id == thing && b.is_thing());
    match (place, want) {
        (Some(i), None) => drop(out.remove(i)),
        (None, Some(b)) => insert(out, theirs, b),
        (Some(i), Some(b)) => out[i] = forced(&out[i], b, keys).map_or_else(|| b.clone(), Arc::new),
        (None, None) => {}
    }
}
fn forced(on: &Block, from: &Block, keys: &[String]) -> Option<Block> {
    let mut out = on.clone();
    for key in keys {
        if key == "rows" {
            out.set_rows(from.rows()?.clone());
            continue;
        }
        let path = Path::parse(key).ok()?;
        let value = path.parts().iter().try_fold(from.values(), |v, k| v.get(k));
        out.set(&path, value).ok()?;
    }
    Some(out).filter(|b| !b.is_plain())
}
