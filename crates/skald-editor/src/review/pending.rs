use super::{News, files::Batch, proposals::Proposals, ways::Ways};
use skald_edit::{
    Foreign, KeyChange, Project, ThingId,
    actions::{Author, Review, Who},
};
use std::{
    collections::{BTreeSet, HashMap, HashSet},
    path::PathBuf,
    time::{Duration, Instant},
};

const SILENCE: Duration = Duration::from_secs(60);

pub type Pick = (u64, ThingId);

#[derive(Clone, Copy, PartialEq, Eq, Hash)]
enum State {
    Open,
    Aside,
    Quiet,
}
struct Entry {
    task: u64,
    what: Foreign,
    state: State,
}
#[derive(Clone)]
pub struct Task {
    pub nr: u64,
    pub by: Author,
    last: Instant,
}
impl Task {
    fn goes_on(&self, by: &Author, now: Instant) -> bool {
        self.by == *by && (by.task.is_some() || now.duration_since(self.last) < SILENCE)
    }
}
struct Mark {
    by: Author,
    new: bool,
    open: bool,
    task: u64,
    keys: Vec<KeyChange>,
}
pub struct Told {
    pub by: Author,
    pub was: String,
    pub pick: Pick,
}
#[derive(Default)]
pub struct Pending {
    pub ways: Ways,
    pub proposals: Proposals,
    pub news: News,
    pub(super) asked: Option<super::reject::Asked>,
    pub(super) look: Option<super::look::Look>,
    pub(super) running: Option<(u32, crate::job::Job)>,
    pub(super) files: Vec<Batch>,
    pub(super) count_files: u64,
    list: Vec<Entry>,
    tasks: Vec<Task>,
    count: u64,
    turn: u64,
    of: HashMap<ThingId, Vec<Mark>>,
}
impl Pending {
    pub fn load(file: PathBuf, proposals: PathBuf) -> Self {
        Self { ways: Ways::load(file), proposals: Proposals::load(proposals), ..Self::default() }
    }
    fn open(&self) -> impl Iterator<Item = &Entry> {
        self.list.iter().filter(|e| e.state == State::Open)
    }
    pub fn len(&self) -> usize {
        self.open().count() + self.open_files().count()
    }
    pub fn is_empty(&self) -> bool {
        self.len() == 0
    }
    pub(super) fn names(&self) -> BTreeSet<&str> {
        let made = self
            .open()
            .map(|e| &e.what.by)
            .chain(self.open_files().map(|b| &b.by))
            .chain(self.proposals.open().map(|p| &p.by));
        made.filter(|by| by.kind == Who::Agent).map(Author::title).collect()
    }
    pub fn waits(&self) -> usize {
        self.len() + self.proposals.open().count()
    }
    pub fn deleted(&self, by: &Author) -> usize {
        let task = self.tasks.iter().rev().find(|t| t.goes_on(by, Instant::now())).map(|t| t.nr);
        self.list.iter().filter(|e| Some(e.task) == task && e.what.removed()).count()
    }
    pub fn turn(&self) -> u64 {
        self.turn + self.proposals.turn()
    }
    pub fn has(&self, t: ThingId) -> bool {
        self.by(t).next().is_some()
    }
    pub fn by(&self, t: ThingId) -> impl Iterator<Item = &Author> {
        self.of.get(&t).into_iter().flatten().filter(|m| m.open).map(|m| &m.by)
    }
    pub fn authors(&self, t: ThingId) -> impl Iterator<Item = &Author> {
        self.of.get(&t).into_iter().flatten().map(|m| &m.by)
    }
    pub fn says(&self, t: ThingId, word: &str) -> bool {
        self.authors(t).any(|by| says(by, word))
    }
    pub fn of_key(&self, p: &Project, t: ThingId, path: &str) -> Option<Told> {
        let marks = self.of.get(&t)?.iter().rev().filter(|m| m.open && !m.new);
        let (m, (_, was, is)) = marks.flat_map(|m| m.keys.iter().map(move |k| (m, k))).find(|(_, k)| k.0 == path)?;
        let was = was.as_ref().map_or_else(|| "not set".into(), crate::inspector::form::short);
        (p.get(t, path) == *is).then(|| Told { by: m.by.clone(), was, pick: (m.task, t) })
    }
    pub fn tasks(&self) -> Vec<(Task, Vec<Foreign>)> {
        let mut out: Vec<(Task, Vec<Foreign>)> = self.tasks.iter().map(|t| (t.clone(), vec![])).collect();
        let at: HashMap<u64, usize> = out.iter().enumerate().map(|(k, t)| (t.0.nr, k)).collect();
        for e in self.open() {
            if let Some(k) = at.get(&e.task) {
                out[*k].1.push(e.what.clone());
            }
        }
        out.retain(|t| !t.1.is_empty() || self.open_files().any(|b| b.task == t.0.nr));
        out
    }
    pub fn picks(&self) -> Vec<Pick> {
        self.open().map(|e| (e.task, e.what.thing)).collect()
    }
    pub(super) fn chosen(&self, picks: &[Pick]) -> Vec<Foreign> {
        let picks: HashSet<&Pick> = picks.iter().collect();
        self.open().filter(|e| picks.contains(&(e.task, e.what.thing))).map(|e| e.what.clone()).collect()
    }
    pub fn add(&mut self, new: Vec<Foreign>) {
        self.add_at(new, Instant::now());
    }
    fn add_at(&mut self, new: Vec<Foreign>, now: Instant) {
        let state = if self.ways.is_off() { State::Quiet } else { State::Open };
        let key = |e: &Entry| (e.task, e.what.thing, e.state);
        let mut at: HashMap<_, usize> = self.list.iter().enumerate().map(|(k, e)| (key(e), k)).collect();
        for what in new {
            let task = self.task(&what.by, now);
            match at.get(&(task, what.thing, state)) {
                Some(k) => self.list[*k].what.join(what),
                None => {
                    at.insert((task, what.thing, state), self.list.len());
                    self.list.push(Entry { task, what, state });
                }
            }
        }
        self.list.retain(|e| !e.what.is_nothing());
        self.mark();
    }
    pub(super) fn task(&mut self, by: &Author, now: Instant) -> u64 {
        if let Some(t) = self.tasks.iter_mut().rev().find(|t| t.goes_on(by, now)) {
            t.last = now;
            return t.nr;
        }
        self.count += 1;
        self.tasks.push(Task { nr: self.count, by: by.clone(), last: now });
        self.count
    }
    pub fn accept(&mut self, picks: &[Pick], key: Option<&str>) {
        let picks: HashSet<&Pick> = picks.iter().collect();
        self.list.retain_mut(|e| {
            if e.state != State::Open || !picks.contains(&(e.task, e.what.thing)) {
                return true;
            }
            key.is_some_and(|key| {
                e.what.settle(key);
                !e.what.is_nothing()
            })
        });
        self.mark();
    }
    pub fn tidy(&mut self, p: &Project) {
        let before = self.list.len();
        self.list.retain(|e| e.what.stands(p));
        if self.list.len() != before {
            self.mark();
        }
    }
    pub fn turn_to(&mut self, way: Review) {
        let was = std::mem::replace(&mut self.ways.now.review, way);
        if was == way {
            return;
        }
        self.ways.before = was;
        if way == Review::Off {
            self.list.iter_mut().for_each(|e| e.state = State::Aside);
            self.files.iter_mut().for_each(|b| b.aside = true);
        } else if was == Review::Off {
            self.list.clear();
            self.files.clear();
        }
        self.mark();
    }
    pub fn look_again(&mut self) {
        if let Some(now) = self.ways.again() {
            self.turn_to(now.review);
            self.ways.now = now;
        }
    }
    pub(super) fn aside(&self) -> usize {
        self.list.iter().filter(|e| e.state == State::Aside).count() + self.files.iter().filter(|b| b.aside).count()
    }
    pub(super) fn bring_back(&mut self) {
        self.list.retain(|e| e.state == State::Aside);
        self.list.iter_mut().for_each(|e| e.state = State::Open);
        self.files.iter_mut().for_each(|b| b.aside = false);
        self.ways.now.review = self.ways.before;
        self.mark();
    }
    pub(super) fn mark(&mut self) {
        self.turn += 1;
        self.of.clear();
        for e in &self.list {
            let (what, open) = (&e.what, e.state == State::Open);
            let mark = Mark { by: what.by.clone(), new: what.added(), open, task: e.task, keys: what.keys() };
            self.of.entry(what.thing).or_default().push(mark);
        }
        let used: HashSet<u64> = self.list.iter().map(|e| e.task).chain(self.files.iter().map(|b| b.task)).collect();
        self.tasks.retain(|t| used.contains(&t.nr));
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
    use skald_edit::json;
    #[test]
    fn an_author_is_found_by_kind_and_by_name() {
        let claude = Author::agent("Claude Code");
        assert!(["agent", "claude", "code"].iter().all(|w| says(&claude, w)));
        assert!(!says(&claude, "file") && !says(&Author::agent(""), "claude"));
        assert!(says(&Author::file(), "file") && !says(&Author::file(), "agent"));
    }
    #[test]
    fn a_minute_of_silence_ends_a_bundle_and_a_named_task_goes_on() {
        let d = std::env::temp_dir().join(format!("skald_bundles_{}", std::process::id()));
        std::fs::create_dir_all(d.join("scenes")).unwrap();
        std::fs::write(d.join("scenes/s.toml"), "[[object]]\nname = \"lamp\"\n").unwrap();
        let mut p = Project::new(&d);
        p.open_scene("s").unwrap();
        let lamp = p.find("s", "lamp").unwrap();
        let (mut all, start) = (Pending::default(), Instant::now());
        for (task, after, bundles) in [
            (None, 0, 1),
            (None, 50, 1),
            (None, 100, 1),
            (None, 170, 2),
            (Some("Walls"), 171, 3),
            (Some("Walls"), 900, 3),
        ] {
            let by = task.map_or(Author::agent("Claude"), |t| Author::agent("Claude").within(t));
            let step = p.step_id();
            p.signed(&by, |p| p.set(lamp, "pos", json!([after + 1, 0, 0]))).unwrap();
            all.add_at(p.foreign_since(step), start + Duration::from_secs(after));
            assert_eq!(all.tasks().len(), bundles, "{task:?} after {after}");
        }
        std::fs::remove_dir_all(d).ok();
    }
}
