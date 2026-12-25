use super::{
    Project,
    file::{Blocks, File},
};
use crate::{ThingId, text::Block};
use anyhow::Result;
use std::{
    collections::{BTreeMap, BTreeSet},
    sync::Arc,
};

#[derive(Clone, Debug, Default, PartialEq)]
pub struct Changes {
    pub added: BTreeSet<ThingId>,
    pub changed: BTreeSet<ThingId>,
    pub removed: BTreeSet<ThingId>,
    pub files: BTreeSet<String>,
}
impl Changes {
    pub fn is_empty(&self) -> bool {
        self.files.is_empty()
    }
    pub fn then(mut self, later: Self) -> Self {
        for id in later.added {
            if self.removed.remove(&id) {
                self.changed.insert(id)
            } else {
                self.added.insert(id)
            };
        }
        self.changed.extend(later.changed.into_iter().filter(|id| !self.added.contains(id)));
        for id in later.removed {
            self.changed.remove(&id);
            if !self.added.remove(&id) {
                self.removed.insert(id);
            }
        }
        self.files.extend(later.files);
        self
    }
    fn add(&mut self, file: &str, old: &[Arc<Block>], new: &[Arc<Block>]) {
        self.files.insert(file.into());
        let had: BTreeSet<ThingId> = old.iter().filter(|b| b.is_thing()).map(|b| b.id).collect();
        let has: BTreeSet<ThingId> = new.iter().filter(|b| b.is_thing()).map(|b| b.id).collect();
        for id in &has {
            if self.removed.remove(id) || had.contains(id) {
                self.changed.insert(*id);
            } else if !self.changed.contains(id) {
                self.added.insert(*id);
            }
        }
        for id in had.difference(&has) {
            if self.added.remove(id) && !self.changed.contains(id) {
                self.changed.insert(*id);
            } else {
                self.changed.remove(id);
                self.removed.insert(*id);
            }
        }
    }
}
struct Diff {
    file: String,
    at: usize,
    old: Blocks,
    new: Blocks,
    was: bool,
    is: bool,
}
pub(super) struct Step {
    nr: u64,
    label: String,
    outside: bool,
    diffs: Vec<Diff>,
}
#[derive(Default)]
pub struct History {
    done: Vec<Step>,
    undone: Vec<Step>,
    count: u64,
    pub(super) depth: u32,
    pub(super) label: String,
    pub(super) before: BTreeMap<String, Option<Blocks>>,
    floor: usize,
    pub news: Changes,
}

impl Project {
    pub fn begin(&mut self, label: &str) {
        if self.history.depth == 0 {
            self.history.label = label.into();
            self.history.before.clear();
        }
        self.call(label);
        self.history.depth += 1;
    }
    pub(super) fn call(&mut self, label: &str) {
        if self.history.label.is_empty() {
            self.history.label = label.into();
        }
    }
    pub fn commit(&mut self) {
        self.history.depth = self.history.depth.saturating_sub(1);
        if self.history.depth == 0 {
            self.finish(false);
        }
    }
    pub fn cancel(&mut self) {
        self.history.depth = 0;
        let label = std::mem::take(&mut self.history.label);
        let diffs = self.diffs();
        self.play(&Step { nr: 0, label, outside: false, diffs }, false);
    }
    pub fn is_open(&self) -> bool {
        self.history.depth > 0
    }
    pub fn transact<T>(&mut self, label: &str, f: impl FnOnce(&mut Self) -> Result<T>) -> Result<T> {
        self.edit(label, f)
    }
    pub(super) fn edit<T>(&mut self, label: &str, f: impl FnOnce(&mut Self) -> Result<T>) -> Result<T> {
        let outer = self.is_open();
        self.begin(label);
        let r = f(self);
        match (&r, outer) {
            (Err(_), false) => self.cancel(),
            _ => self.commit(),
        }
        r
    }
    pub(super) fn touch(&mut self, file: &str) {
        self.revision += 1;
        if !self.history.before.contains_key(file) {
            let now = self.files.get(file).map(|f| f.blocks.clone());
            self.history.before.insert(file.into(), now);
        }
    }
    pub(super) fn close_outside(&mut self) {
        self.history.depth = 0;
        self.finish(true);
    }
    fn finish(&mut self, outside: bool) {
        let label = std::mem::take(&mut self.history.label);
        let diffs = self.diffs();
        if diffs.is_empty() {
            return;
        }
        diffs.iter().for_each(|d| self.history.news.add(&d.file, &d.old, &d.new));
        self.history.count += 1;
        self.revision += 1;
        self.history.done.push(Step { nr: self.history.count, label, outside, diffs });
        self.history.undone.clear();
    }
    fn diffs(&mut self) -> Vec<Diff> {
        let mut v = vec![];
        for (file, old) in std::mem::take(&mut self.history.before) {
            let new = self.files.get(&file).map(|f| f.blocks.clone());
            let (was, is) = (old.is_some(), new.is_some());
            let (mut old, mut new) = (old.unwrap_or_default(), new.unwrap_or_default());
            let at = old.iter().zip(&new).take_while(|(a, b)| Arc::ptr_eq(a, b)).count();
            let tail =
                old[at..].iter().rev().zip(new[at..].iter().rev()).take_while(|(a, b)| Arc::ptr_eq(a, b)).count();
            old = old[at..old.len() - tail].to_vec();
            new = new[at..new.len() - tail].to_vec();
            if !old.is_empty() || !new.is_empty() || was != is {
                v.push(Diff { file, at, old, new, was, is });
            }
        }
        v
    }
    fn play(&mut self, s: &Step, forward: bool) {
        for d in &s.diffs {
            let (from, to, stays) = if forward { (&d.old, &d.new, d.is) } else { (&d.new, &d.old, d.was) };
            let f = self.files.entry(d.file.clone()).or_insert_with(|| File { blocks: vec![], disk: None });
            f.blocks.splice(d.at..d.at + from.len(), to.iter().cloned());
            if !stays && f.disk.is_none() {
                self.files.remove(&d.file);
            }
            self.history.news.add(&d.file, from, to);
        }
        self.revision += 1;
    }
    fn declared_again(&mut self, s: &Step) {
        s.diffs.iter().for_each(|d| self.declare_again(&d.file));
    }
    pub fn undo(&mut self) -> Option<String> {
        self.history.depth = 0;
        self.finish(false);
        if self.history.done.len() <= self.history.floor {
            return None;
        }
        let s = self.history.done.pop()?;
        self.play(&s, false);
        self.declared_again(&s);
        self.history.undone.push(s);
        self.history.undone.last().map(|s| s.label.clone())
    }
    pub(super) fn set_floor(&mut self) -> Vec<Step> {
        self.history.floor = self.history.done.len();
        std::mem::take(&mut self.history.undone)
    }
    pub(super) fn go_back(&mut self, files: BTreeMap<String, File>) {
        self.history.depth = 0;
        self.history.before = self.files.iter().map(|(n, f)| (n.clone(), Some(f.blocks.clone()))).collect();
        for name in files.keys() {
            self.history.before.entry(name.clone()).or_insert(None);
        }
        self.files = files;
        for d in self.diffs() {
            self.history.news.add(&d.file, &d.old, &d.new);
        }
        self.history.done.truncate(std::mem::take(&mut self.history.floor));
        self.revision += 1;
    }
    pub(super) fn set_undone(&mut self, undone: Vec<Step>) {
        self.history.undone = undone;
    }
    pub fn redo(&mut self) -> Option<String> {
        self.history.depth = 0;
        self.finish(false);
        let s = self.history.undone.pop()?;
        self.play(&s, true);
        self.declared_again(&s);
        self.history.done.push(s);
        self.history.done.last().map(|s| s.label.clone())
    }
    pub fn steps(&self) -> (Vec<(&str, bool)>, usize) {
        let h = &self.history;
        let all = h.done.iter().chain(h.undone.iter().rev()).map(|s| (s.label.as_str(), s.outside)).collect();
        (all, h.done.len())
    }
    pub fn step_ids(&self) -> Vec<u64> {
        self.history.done.iter().chain(self.history.undone.iter().rev()).map(|s| s.nr).collect()
    }
    pub fn step_id(&self) -> u64 {
        self.history.done.last().map_or(0, |s| s.nr)
    }
    pub(super) fn last_outside(&self) -> impl Iterator<Item = (&str, &Blocks, &Blocks)> {
        let s = self.history.done.last().filter(|s| s.outside);
        s.into_iter().flat_map(|s| &s.diffs).map(|d| (d.file.as_str(), &d.old, &d.new))
    }
    pub fn take_changes(&mut self) -> Changes {
        std::mem::take(&mut self.history.news)
    }
}
