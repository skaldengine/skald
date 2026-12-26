use super::{Project, file::Blocks};
use crate::{Item, ThingId, actions::Answer, text::Block};
use anyhow::{Context, Result};
use skald_core::{
    assets::Assets,
    scene::{Origin, ThingKind},
    world::Entity,
};
use std::{
    collections::{BTreeMap, BTreeSet},
    sync::Arc,
};

pub type Shown = BTreeMap<String, Blocks>;

#[derive(Clone)]
pub struct Seen {
    texts: BTreeMap<String, Arc<str>>,
    shown: Shown,
}

impl Project {
    pub fn publish(&mut self, a: &Assets) {
        let seen = self.pretended.clone().unwrap_or_else(|| self.seen());
        a.unsaved.replace(seen.texts);
        self.shown = seen.shown;
    }
    fn seen(&self) -> Seen {
        let shown = self.files.iter().map(|(n, f)| (n.clone(), f.blocks.clone())).collect();
        Seen { texts: self.unsaved(), shown }
    }
    pub fn seen_after(&mut self, work: impl FnOnce(&mut Self) -> Result<Answer>) -> Result<Seen> {
        let mut seen = None;
        self.attempt(true, |p| {
            let answer = work(p)?;
            seen = Some(p.seen());
            Ok(answer)
        })?;
        seen.context("nothing came of it")
    }
    pub fn pretend(&mut self, seen: Option<Seen>) -> BTreeSet<String> {
        let before = self.pretended.take().unwrap_or_else(|| self.seen()).texts;
        let after = seen.as_ref().map_or_else(|| self.unsaved(), |s| s.texts.clone());
        self.pretended = seen;
        let other = |name: &&String| before.get(*name) != after.get(*name);
        before.keys().chain(after.keys()).filter(other).cloned().collect()
    }
    pub fn unsaved(&self) -> BTreeMap<String, Arc<str>> {
        let dirty = self.files.iter().filter(|(_, f)| f.dirty() && !(f.is_gone() && f.disk.is_none()));
        dirty.map(|(n, f)| (n.clone(), f.text().into())).collect()
    }
    pub fn resolve(&self, o: &Origin, row: Option<u32>) -> Option<Item> {
        let now = self.shown.get(&*o.file).or_else(|| self.files.get(&*o.file).map(|f| &f.blocks))?;
        let (at, b) = now.iter().enumerate().filter(|(_, b)| b.list && b.key == o.kind.key()).nth(o.nr as usize)?;
        let row = match row {
            Some(r) => Some(b.rows()?.rows().nth(r as usize)?.id),
            None if o.kind == ThingKind::Prefab => b.rows().and_then(|r| {
                let first = now[..at].iter().map(|b| b.lines()).sum::<usize>() + b.above_rows() + 1;
                r.rows().find(|l| r.index(l.id).is_some_and(|i| first + i == o.line as usize)).map(|l| l.id)
            }),
            None => None,
        };
        let i = Item { thing: b.id, row };
        self.exists(i).then_some(i)
    }
    pub fn hit(&self, e: &Entity) -> Option<(Item, Option<Item>)> {
        let o = e.origin.as_ref()?;
        let part = self.resolve(o, e.row);
        if o.within.is_none() { Some((part?, None)) } else { Some((self.resolve(o.root(), None)?, part)) }
    }
    pub fn origin(&self, i: impl Into<Item>) -> Option<(Origin, Option<u32>)> {
        let i = i.into();
        let (file, at) = self.at(i.thing)?;
        let b = &self.files[file].blocks;
        let kind = ThingKind::from_key(&b[at].key).filter(|_| b[at].list)?;
        let nr = b[..at].iter().filter(|x: &&Arc<Block>| x.list && x.key == b[at].key).count() as u32;
        let row = match i.row {
            Some(r) => Some(b[at].rows()?.rows().position(|l| l.id == r)? as u32),
            None => None,
        };
        Some((Origin { file: file.into(), kind, nr, line: self.line(i.thing)?, within: None }, row))
    }
    pub fn instances(&self, prefab: &str) -> Vec<ThingId> {
        let all = self.files.values().flat_map(|f| &f.blocks).filter(|b| b.list && b.key == "prefab");
        all.filter(|b| super::query::text(b, "prefab") == prefab).map(|b| b.id).collect()
    }
}
