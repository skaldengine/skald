use super::{
    super::review::{Foreign, foreign},
    Project,
};
use crate::actions::{Author, Who};

impl Project {
    pub fn signed<T>(&mut self, by: &Author, work: impl FnOnce(&mut Self) -> T) -> T {
        let before = self.history.count;
        let out = work(self);
        if by.kind != Who::Human {
            (before + 1..=self.history.count).for_each(|nr| drop(self.history.by.insert(nr, by.clone())));
        }
        out
    }
    pub fn authors(&self) -> Vec<Author> {
        let h = &self.history;
        h.done.iter().chain(h.undone.iter().rev()).map(|s| self.author(s.nr, s.outside)).collect()
    }
    fn author(&self, nr: u64, outside: bool) -> Author {
        if outside { Author::file() } else { self.history.by.get(&nr).cloned().unwrap_or_default() }
    }
    pub fn foreign_since(&self, step: u64) -> Vec<Foreign> {
        let mut out = vec![];
        for s in self.history.done.iter().filter(|s| s.nr > step) {
            let by = self.author(s.nr, s.outside);
            if by.kind != Who::Human {
                out.extend(foreign(s.diffs.iter().map(|d| (d.file.as_str(), &d.old, &d.new)), &by));
            }
        }
        out
    }
}
