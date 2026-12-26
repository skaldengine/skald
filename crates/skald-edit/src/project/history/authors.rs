use super::{
    super::review::{Foreign, foreign},
    Project,
};
use crate::actions::{Author, Who};

pub struct Voice {
    by: Author,
    was: Option<Author>,
    before: u64,
}

impl Project {
    pub fn signed<T>(&mut self, by: &Author, work: impl FnOnce(&mut Self) -> T) -> T {
        let voice = self.speak_as(by);
        let out = work(self);
        self.end_speaking(voice);
        out
    }
    pub fn speak_as(&mut self, by: &Author) -> Voice {
        let by = self.with_task(by);
        let was = self.history.speaker.replace(by.clone());
        Voice { by, was, before: self.history.count }
    }
    pub fn end_speaking(&mut self, voice: Voice) {
        self.history.speaker = voice.was;
        if voice.by.kind != Who::Human {
            let new = voice.before + 1..=self.history.count;
            new.for_each(|nr| drop(self.history.by.insert(nr, voice.by.clone())));
        }
    }
    pub fn with_task(&self, by: &Author) -> Author {
        match self.history.tasks.get(&by.name).filter(|_| by.kind == Who::Agent && by.task.is_none()) {
            Some(task) => by.clone().within(task),
            None => by.clone(),
        }
    }
    pub fn speaker(&self) -> Option<&Author> {
        self.history.speaker.as_ref()
    }
    pub(crate) fn task(&mut self, title: Option<&str>) -> Option<String> {
        let name = self.history.speaker.as_ref().map(|by| by.name.clone()).unwrap_or_default();
        match title {
            Some(title) => self.history.tasks.insert(name, title.into()),
            None => self.history.tasks.remove(&name),
        }
    }
    pub(crate) fn nameless(&mut self) {
        self.history.label.clear();
    }
    pub fn authors(&self) -> Vec<Author> {
        let h = &self.history;
        h.done.iter().chain(h.undone.iter().rev()).map(|s| self.author(s.nr, s.outside)).collect()
    }
    pub(super) fn author(&self, nr: u64, outside: bool) -> Author {
        match outside {
            true if self.history.mine.contains(&nr) => Author::human(),
            true => Author::file(),
            false => self.history.by.get(&nr).cloned().unwrap_or_default(),
        }
    }
    pub fn foreign_since(&self, step: u64) -> Vec<Foreign> {
        self.foreign_where(|nr, by| nr > step && by.kind != Who::Human)
    }
    pub fn foreign_where(&self, fits: impl Fn(u64, &Author) -> bool) -> Vec<Foreign> {
        let mut out = vec![];
        for s in &self.history.done {
            let by = self.author(s.nr, s.outside);
            if fits(s.nr, &by) {
                out.extend(foreign(s.diffs.iter().map(|d| (d.file.as_str(), &d.old, &d.new)), &by));
            }
        }
        out
    }
    pub fn foreign_of(&self, step: u64) -> Vec<Foreign> {
        let h = &self.history;
        let Some(s) = h.done.iter().rev().chain(h.undone.iter()).find(|s| s.nr == step) else { return vec![] };
        let by = self.author(s.nr, s.outside);
        foreign(s.diffs.iter().map(|d| (d.file.as_str(), &d.old, &d.new)), &by)
    }
}
