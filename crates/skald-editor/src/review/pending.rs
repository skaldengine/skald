use skald_edit::{
    Foreign, KeyChange, Project, ThingId, Value,
    actions::{Author, Who},
};
use std::collections::{HashMap, HashSet};

#[derive(Default)]
pub struct Pending {
    pub list: Vec<Foreign>,
    turn: u64,
    of: HashMap<ThingId, Vec<Mark>>,
}
struct Mark {
    by: Author,
    new: bool,
    keys: Vec<KeyChange>,
}
impl Pending {
    pub fn is_empty(&self) -> bool {
        self.list.is_empty()
    }
    pub fn turn(&self) -> u64 {
        self.turn
    }
    pub fn has(&self, t: ThingId) -> bool {
        self.of.contains_key(&t)
    }
    pub fn by(&self, t: ThingId) -> impl Iterator<Item = &Author> {
        self.of.get(&t).into_iter().flatten().map(|m| &m.by)
    }
    pub fn says(&self, t: ThingId, word: &str) -> bool {
        self.by(t).any(|by| says(by, word))
    }
    pub fn of_key(&self, p: &Project, t: ThingId, path: &str) -> Option<(&Author, Option<&Value>)> {
        let marks = self.of.get(&t)?.iter().rev().filter(|m| !m.new);
        let mut hits = marks.flat_map(move |m| m.keys.iter().filter(move |k| k.0 == path).map(move |k| (&m.by, k)));
        let (by, (_, was, is)) = hits.next()?;
        (p.get(t, path) == *is).then_some((by, was.as_ref()))
    }
    pub fn add(&mut self, new: Vec<Foreign>) {
        let key = |f: &Foreign| (f.thing, f.by.clone());
        let mut at: HashMap<_, usize> = self.list.iter().enumerate().map(|(k, f)| (key(f), k)).collect();
        for f in new {
            match at.get(&key(&f)) {
                Some(k) => self.list[*k].join(f),
                None => {
                    at.insert(key(&f), self.list.len());
                    self.list.push(f);
                }
            }
        }
        self.list.retain(|f| !f.is_nothing());
        self.count();
    }
    pub fn done(&mut self, all: &[Foreign]) {
        let gone: HashSet<_> = all.iter().map(|f| (f.thing, &f.by)).collect();
        self.list.retain(|f| !gone.contains(&(f.thing, &f.by)));
        self.count();
    }
    pub fn tidy(&mut self, p: &Project) {
        let before = self.list.len();
        self.list.retain(|f| f.stands(p));
        if self.list.len() != before {
            self.count();
        }
    }
    pub fn clear(&mut self) {
        self.list.clear();
        self.count();
    }
    fn count(&mut self) {
        self.turn += 1;
        self.of.clear();
        for f in &self.list {
            let mark = Mark { by: f.by.clone(), new: f.added(), keys: f.keys() };
            self.of.entry(f.thing).or_default().push(mark);
        }
    }
}
pub fn who(by: &Author) -> &'static str {
    match by.kind {
        Who::Human => "human",
        Who::Agent => "agent",
        Who::File => "file",
        Who::Game => "game",
    }
}
pub fn says(by: &Author, word: &str) -> bool {
    word == who(by) || !by.name.is_empty() && by.name.to_lowercase().contains(word)
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn an_author_is_found_by_kind_and_by_name() {
        let claude = Author::agent("Claude Code");
        assert!(["agent", "claude", "code"].iter().all(|w| says(&claude, w)));
        assert!(!says(&claude, "file") && !says(&Author::agent(""), "claude"));
        assert!(says(&Author::file(), "file") && !says(&Author::file(), "agent"));
    }
}
