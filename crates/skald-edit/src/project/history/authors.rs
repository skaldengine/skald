use super::{
    super::review::{Foreign, foreign},
    Project,
};
use crate::actions::{Author, Who};

impl Project {
    pub fn signed<T>(&mut self, by: &Author, work: impl FnOnce(&mut Self) -> T) -> T {
        let by = self.with_task(by);
        let before = self.history.count;
        let was = self.history.speaker.replace(by.clone());
        let out = work(self);
        self.history.speaker = was;
        if by.kind != Who::Human {
            (before + 1..=self.history.count).for_each(|nr| drop(self.history.by.insert(nr, by.clone())));
        }
        out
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
        if outside { Author::file() } else { self.history.by.get(&nr).cloned().unwrap_or_default() }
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
