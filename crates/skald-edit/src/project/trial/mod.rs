mod choose;
mod compare;
mod side;
mod spread;

pub use compare::{PlayChange, PlayWhat};
pub use spread::Spread;

use super::{
    Conflict, Project,
    file::{Blocks, File, same},
    history::Step,
    merge::weave,
};
use crate::text::is_toml;
use std::collections::{BTreeMap, BTreeSet};

type Files = BTreeMap<String, File>;
type Texts = BTreeMap<String, Blocks>;

pub struct Trial {
    files: Files,
    conflicts: Vec<Conflict>,
    undone: Vec<Step>,
}
impl Trial {
    pub(super) fn opened(&mut self, file: &str, f: &File) {
        self.files.insert(file.into(), f.clone());
    }
}

pub struct Played {
    start: Texts,
    base: Texts,
    now: Texts,
    pub changes: Vec<PlayChange>,
}
impl Played {
    fn new(start: &Files, base: &Files, now: &Files) -> Self {
        let (start, base, now) = (texts(start), texts(base), texts(now));
        let changes = compare::changes(&start, &base, &now);
        Self { start, base, now, changes }
    }
}

impl Project {
    pub fn is_trial(&self) -> bool {
        self.trial.is_some()
    }
    pub fn begin_trial(&mut self) {
        while self.is_open() {
            self.commit();
        }
        if self.trial.is_none() {
            let (files, conflicts) = (self.files.clone(), self.conflicts.clone());
            self.trial = Some(Trial { files, conflicts, undone: self.set_floor() });
        }
    }
    pub fn trial_changes(&self) -> Vec<PlayChange> {
        let Some(t) = &self.trial else { return vec![] };
        Played::new(&t.files, &self.with_outside(t).0, &self.files).changes
    }
    pub fn end_trial(&mut self) -> Option<Played> {
        while self.is_open() {
            self.commit();
        }
        let t = self.trial.take()?;
        let (base, conflicts) = self.with_outside(&t);
        let played = Played::new(&t.files, &base, &self.files);
        let is_text = |f: &&String| !is_toml(f);
        let names: BTreeSet<String> = t.files.keys().chain(self.files.keys()).filter(is_text).cloned().collect();
        let written: Vec<(String, Option<File>)> =
            names.into_iter().map(|n| (n.clone(), self.files.get(&n).cloned())).collect();
        self.go_back(t.files);
        let before = self.step_id();
        self.conflicts = t.conflicts;
        self.add_conflicts(conflicts);
        self.begin("Changed outside");
        let all: BTreeSet<String> = self.files.keys().chain(base.keys()).filter(|f| is_toml(f)).cloned().collect();
        for file in all {
            self.put_file(&file, base.get(&file).cloned());
        }
        self.close_outside();
        self.begin("Write scripts while playing");
        for (file, f) in written {
            self.put_file(&file, f);
        }
        self.commit();
        if self.step_id() == before {
            self.set_undone(t.undone);
        }
        Some(played)
    }
    fn put_file(&mut self, file: &str, new: Option<File>) {
        let alike = match (self.files.get(file), &new) {
            (Some(a), Some(b)) => same(&a.blocks, &b.blocks),
            (None, None) => true,
            _ => false,
        };
        if !alike {
            self.touch(file);
        }
        match new {
            Some(f) => drop(self.files.insert(file.into(), f)),
            None => drop(self.files.remove(file)),
        }
    }
    pub(super) fn own_files(&self) -> impl Iterator<Item = (&String, &File)> {
        let trial = self.trial.as_ref();
        let kept = trial.into_iter().flat_map(|t| &t.files).filter(|(n, _)| is_toml(n));
        kept.chain(self.files.iter().filter(move |(n, _)| trial.is_none() || !is_toml(n)))
    }
    fn with_outside(&self, t: &Trial) -> (Files, Vec<Conflict>) {
        let (mut files, mut conflicts) = (t.files.clone(), vec![]);
        let all: BTreeSet<&String> = t.files.keys().chain(self.files.keys()).filter(|f| is_toml(f)).collect();
        for file in all {
            let was = t.files.get(file);
            let disk = self.files.get(file).and_then(|f| f.disk.as_ref());
            match (was.and_then(|f| f.disk.as_ref()), disk) {
                (None, None) => {}
                (Some(a), Some(b)) if a.text == b.text => {}
                (_, Some(d)) => {
                    let own = was.cloned().unwrap_or(File { blocks: vec![], disk: None });
                    let (f, new) = weave(file, own, d.clone());
                    files.insert(file.clone(), f);
                    conflicts.extend(new);
                }
                (Some(_), None) => match was.filter(|f| f.dirty()) {
                    Some(f) => drop(files.insert(file.clone(), File { disk: None, ..f.clone() })),
                    None => drop(files.remove(file)),
                },
            }
        }
        (files, conflicts)
    }
}
fn texts(files: &Files) -> Texts {
    let there = files.iter().filter(|(n, f)| is_toml(n) && !f.is_gone());
    there.map(|(n, f)| (n.clone(), f.blocks.clone())).collect()
}
