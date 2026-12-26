use super::{
    super::{Project, files::moved, objects::Stage},
    Diff, Step,
    swap::{Hit, State, swap, weave},
};
use crate::{
    ThingId,
    actions::{Author, Who},
};
use anyhow::{Result, bail};
use std::{collections::BTreeSet, mem::take};

const TANGLED: &str = "others changed the same files as a whole since";

#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum Over {
    Ask,
    Leave,
    Take,
}
#[derive(Clone, Debug, PartialEq)]
pub struct Left {
    pub thing: ThingId,
    pub name: String,
    pub key: String,
    pub by: Author,
}
#[derive(Clone, Debug, PartialEq)]
pub enum Turned {
    Nothing,
    Done { label: String, left: Vec<Left> },
    Clash { label: String, left: Vec<Left> },
}
impl Left {
    fn new(h: Hit, by: &Author) -> Self {
        Self { thing: h.thing, name: h.name, key: h.key, by: by.clone() }
    }
    pub fn what(&self) -> String {
        if self.key.is_empty() { self.name.clone() } else { format!("{} of {}", self.key, self.name) }
    }
}
pub fn clash(left: &[Left]) -> String {
    let mut by: Vec<&str> = left.iter().map(|l| l.by.person()).collect();
    by.sort();
    by.dedup();
    let what: Vec<String> = left.iter().map(Left::what).collect();
    format!(
        "{} changed {} since, so nothing was taken back. Read it again, or repeat with --over",
        by.join(" and "),
        what.join(", ")
    )
}
pub fn left_alone(left: &[Left]) -> Option<String> {
    let what: Vec<String> = left.iter().map(Left::what).collect();
    (!what.is_empty()).then(|| format!("left alone, because somebody changed it since: {}", what.join(", ")))
}
fn note(all: &mut Vec<Left>, new: Vec<Hit>, by: &Author) {
    for h in new {
        if !all.iter().any(|l| l.thing == h.thing && l.key == h.key) {
            all.push(Left::new(h, by));
        }
    }
}

impl Project {
    pub fn undo_of(&mut self, by: &Author, over: Over) -> Result<Turned> {
        self.close();
        let last = self.history.done.iter().rposition(|s| self.is_of(s, by));
        let Some(i) = last.filter(|i| *i >= self.history.floor) else { return Ok(Turned::Nothing) };
        let was = self.history.done[i..].to_vec();
        let label = was[0].label.clone();
        let mut left = vec![];
        if was.len() > 1 {
            let Some(new) = self.lifted(&was, over == Over::Take, &mut left) else {
                bail!(
                    "'{label}' cannot be taken back alone, {TANGLED}. A click in History goes back to before all of it"
                )
            };
            if over == Over::Ask && !left.is_empty() {
                return Ok(Turned::Clash { label, left });
            }
            self.history.done.truncate(i);
            self.history.done.extend(new);
        }
        let checked = was.len() > 1 && self.fault(&was[0]).is_none();
        let told = self.undo();
        let fault = if checked && told.is_some() { self.fault(&was[0]) } else { None };
        if told.is_some() && fault.is_none() {
            self.history.undone.last_mut().into_iter().for_each(|s| s.back = Some(by.clone()));
            return Ok(Turned::Done { label, left });
        }
        if told.is_some() {
            self.redo();
        }
        self.history.done.truncate(i);
        self.history.done.extend(was);
        match self.take_trouble().or(fault) {
            Some(why) => bail!("'{label}' cannot be taken back alone: {why}"),
            None => Ok(Turned::Nothing),
        }
    }
    pub fn turn_of(&mut self, by: &Author, forward: bool, over: Over) -> Result<Turned> {
        if forward { self.redo_of(by) } else { self.undo_of(by, over) }
    }
    pub fn redo_of(&mut self, by: &Author) -> Result<Turned> {
        self.close();
        let all = &self.history.undone;
        let Some(last) = all.last() else { return Ok(Turned::Nothing) };
        let went_back = last.back.clone().unwrap_or_default().is(by);
        let i = if went_back { Some(all.len() - 1) } else { all.iter().rposition(|s| self.is_of(s, by)) };
        let Some(i) = i else { return Ok(Turned::Nothing) };
        let was = all[i..].to_vec();
        let label = was[0].label.clone();
        let Some(mut new) = self.lowered(was.clone()) else {
            bail!("'{label}' cannot be done again alone, {TANGLED}. A click in History brings back all of it")
        };
        let left = new.last_mut().map(|s| take(&mut s.left)).unwrap_or_default();
        self.history.undone.truncate(i);
        self.history.undone.extend(new);
        let sound = self.fault(&was[0]).is_none();
        let told = self.redo();
        let fault = if sound && told.is_some() { self.fault(&was[0]) } else { None };
        if told.is_some() && fault.is_none() {
            return Ok(Turned::Done { label, left });
        }
        if told.is_some() {
            self.undo();
        }
        self.history.undone.truncate(i);
        self.history.undone.extend(was);
        match self.take_trouble().or(fault) {
            Some(why) => bail!("'{label}' cannot be done again: {why}"),
            None => Ok(Turned::Nothing),
        }
    }
    pub fn own(&self, by: &Author, forward: bool) -> Vec<String> {
        let h = &self.history;
        let all = if forward { &h.undone[..] } else { &h.done[h.floor..] };
        all.iter().rev().filter(|s| self.is_of(s, by)).map(|s| s.label.clone()).collect()
    }
    pub fn nothing_of(&self, forward: bool) -> String {
        let (all, word) = if forward { (&self.history.undone, "redo") } else { (&self.history.done, "undo") };
        match all.last() {
            None => format!("there is nothing to {word}"),
            Some(s) if s.outside && self.history.mine.contains(&s.nr) => {
                format!("'{}' changed whole files, {word} does not reach that. The history does", s.label)
            }
            Some(s) => {
                let by = self.author(s.nr, s.outside);
                format!("there is nothing of yours to {word}, '{}' came from {}", s.label, by.person())
            }
        }
    }
    pub fn turned_step(&self, forward: bool) -> u64 {
        let all = if forward { &self.history.done } else { &self.history.undone };
        all.last().map_or(0, |s| s.nr)
    }
    pub fn newest_step(&self) -> u64 {
        self.history.count
    }
    pub(super) fn keep_undone(&mut self, outside: bool) {
        let mut undone = take(&mut self.history.undone);
        let by = if outside { Author::file() } else { self.history.speaker.clone().unwrap_or_default() };
        if undone.is_empty() || by.kind == Who::Human {
            return;
        }
        let Some(mut new) = self.history.done.last().cloned() else { return };
        let mut at = self.state(&new);
        new.turn(&mut at, false);
        let mut kept = vec![];
        while let Some(mut step) = undone.pop() {
            if self.crosses(&step, &new) || step.shares_whole_files(&new) {
                break;
            }
            let Some((again, rest, hits)) = beside(&step, &new, &at) else { break };
            step.turn(&mut at, true);
            step.diffs = again;
            note(&mut step.left, hits, &by);
            new.diffs = rest;
            kept.push(step);
        }
        kept.reverse();
        self.history.undone = kept;
    }
    fn close(&mut self) {
        self.history.depth = 0;
        self.finish(false);
    }
    fn is_of(&self, s: &Step, by: &Author) -> bool {
        !(s.outside && by.kind == Who::Human) && self.author(s.nr, s.outside).is(by)
    }
    fn state(&self, s: &Step) -> State {
        let now = |file: &String| self.files.get(file).map(|f| f.blocks.clone()).unwrap_or_default();
        s.diffs.iter().map(|d| (d.file.clone(), now(&d.file))).collect()
    }
    fn lifted(&self, was: &[Step], over: bool, left: &mut Vec<Left>) -> Option<Vec<Step>> {
        let (mut x, mut out) = (was[0].clone(), vec![]);
        let mut at = self.state(&x);
        was[1..].iter().rev().for_each(|s| s.turn(&mut at, false));
        for y in &was[1..] {
            let new = swap(&x, y, &at, over).filter(|_| !self.crosses(&x, y))?;
            y.turn(&mut at, true);
            note(left, new.hits, &self.author(y.nr, y.outside));
            out.push(new.first);
            x = new.then;
        }
        out.push(x);
        Some(out)
    }
    fn lowered(&self, mut all: Vec<Step>) -> Option<Vec<Step>> {
        for k in 1..all.len() {
            let mut at = self.state(&all[k - 1]);
            all[k..].iter().rev().for_each(|s| s.turn(&mut at, true));
            let new = swap(&all[k], &all[k - 1], &at, false).filter(|_| !self.crosses(&all[k], &all[k - 1]))?;
            (all[k - 1], all[k]) = (new.then, new.first);
        }
        Some(all)
    }
    fn crosses(&self, x: &Step, y: &Step) -> bool {
        let files = |s: &Step| s.diffs.iter().map(|d| d.file.clone()).chain(self.ends(s)).collect::<Vec<_>>();
        let inside = |a: &str, b: &str| moved(a, b, b).is_some() || moved(b, a, a).is_some();
        let hits = |ends: Vec<String>, all: Vec<String>| ends.iter().any(|e| all.iter().any(|f| inside(e, f)));
        hits(self.ends(x), files(y)) || hits(self.ends(y), files(x))
    }
    fn fault(&self, s: &Step) -> Option<String> {
        let stages: BTreeSet<Stage> = s.diffs.iter().filter_map(|d| Stage::of(&d.file)).collect();
        let read = |s: &Stage| self.has(&s.main()).then(|| self.read_stage(s).err()).flatten();
        stages.iter().find_map(read).map(|fault| fault.to_string())
    }
}
fn beside(step: &Step, new: &Step, at: &State) -> Option<(Vec<Diff>, Vec<Diff>, Vec<Hit>)> {
    let (mut again, mut rest, mut hits) = (vec![], vec![], vec![]);
    for d in &step.diffs {
        let Some(other) = new.on(&d.file) else {
            again.push(d.clone());
            continue;
        };
        let start = at.get(&d.file)?;
        let (mut mine, mut theirs) = (start.clone(), start.clone());
        d.turn(&mut mine, true);
        other.turn(&mut theirs, true);
        let woven = weave(&d.file, start, &theirs, &mine, false)?;
        again.extend(Diff::between(&d.file, Some(theirs), Some(woven.blocks.clone())));
        rest.extend(Diff::between(&d.file, Some(mine), Some(woven.blocks)));
        hits.extend(woven.hits);
    }
    rest.extend(new.diffs.iter().filter(|d| step.on(&d.file).is_none()).cloned());
    Some((again, rest, hits))
}
