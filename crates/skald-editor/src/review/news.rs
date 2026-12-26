use anyhow::{Result, bail, ensure};
use skald_edit::{
    Foreign, Item, Project,
    actions::{Author, Change, Who},
};
use std::{
    collections::{BTreeMap, VecDeque},
    time::{Duration, Instant},
};

const LINES: usize = 5;
const LISTED: usize = 40;
const MOST: usize = 200;
const KEPT: usize = 1000;
const AWAKE: Duration = Duration::from_secs(60);

struct Event {
    nr: u64,
    by: Author,
    text: String,
    what: Vec<Foreign>,
}
struct Agent {
    seen: u64,
    last: Instant,
    out: bool,
}
#[derive(Default)]
pub struct News {
    pub paused: bool,
    pub typing: bool,
    pub speaker: Author,
    pub(super) at: Option<super::happened::At>,
    list: VecDeque<Event>,
    count: u64,
    agents: BTreeMap<String, Agent>,
}
impl News {
    pub fn rev(&self) -> u64 {
        self.count
    }
    pub fn add(&mut self, by: &Author, text: &str, what: Vec<Foreign>) {
        self.count += 1;
        let text = format!("{}: {text}", speaks(by));
        self.list.push_back(Event { nr: self.count, by: by.clone(), text, what });
        if self.list.len() > KEPT {
            self.list.pop_front();
        }
    }
    pub fn may(&self, by: &Author, touches: bool) -> Result<()> {
        if by.kind != Who::Agent {
            return Ok(());
        }
        let is_out = self.agents.get(&by.name).is_some_and(|a| a.out);
        ensure!(!is_out, "the human has ended your connection to the editor. Ask them before you go on");
        if touches && self.paused {
            bail!("the human has paused all agents, so nothing changes now. Reading works, try again later");
        }
        Ok(())
    }
    pub fn greet(&mut self, by: &Author) {
        self.speaker = by.clone();
        if by.kind == Who::Agent {
            let new = Agent { seen: self.count, last: Instant::now(), out: false };
            self.agents.entry(by.name.clone()).or_insert(new).last = Instant::now();
        }
    }
    pub fn tell(&mut self, by: &Author) -> Vec<String> {
        let seen = self.agents.get(&by.name).map_or(self.count, |a| a.seen);
        let all = self.theirs(by).count();
        let mut lines: Vec<String> = self.theirs(by).take(LINES).map(|e| e.text.clone()).collect();
        if all > LINES {
            lines.push(format!("and {} more, see edit list --since {seen}", all - LINES));
        }
        if let Some(a) = self.agents.get_mut(&by.name) {
            a.seen = self.count;
        }
        lines
    }
    pub fn since(&self, nr: Option<u64>) -> Vec<&str> {
        let from = nr.unwrap_or(self.count.saturating_sub(LISTED as u64));
        self.list.iter().filter(|e| e.nr > from).take(MOST).map(|e| e.text.as_str()).collect()
    }
    fn theirs(&self, by: &Author) -> impl DoubleEndedIterator<Item = &Event> {
        let seen = self.agents.get(&by.name).map_or(self.count, |a| a.seen);
        self.list.iter().filter(move |e| e.nr > seen && !e.by.is(by))
    }
    pub fn is_quiet(&self, by: &Author) -> bool {
        self.theirs(by).all(|e| e.what.is_empty())
    }
    pub fn clash(&self, p: &Project, by: &Author, changed: &[Change]) -> Option<String> {
        changed.iter().find_map(|c| {
            let item = item(p, c)?;
            self.theirs(by).rev().find_map(|e| {
                let f = e.what.iter().find(|f| f.thing == item.thing)?;
                let who = e.by.person();
                if c.key.is_empty() {
                    let did = if f.added() { "added" } else { "changed" };
                    return Some(format!(
                        "changed_meanwhile: {who} {did} {} since you last looked, and you want to delete it. {AGAIN}",
                        c.object
                    ));
                }
                let hit = !f.added() && f.keys().iter().any(|k| meets(&k.0, &c.key, item.is_part()));
                hit.then(|| {
                    let now = if c.old.is_null() { "not set".into() } else { c.old.to_string() };
                    let want = if c.new.is_null() { "to remove it".into() } else { c.new.to_string() };
                    format!(
                        "changed_meanwhile: {} of {} is {now} now, {who} changed it since you last looked, and you \
                         want {want}. {AGAIN}",
                        c.key, c.object
                    )
                })
            })
        })
    }
    pub fn awake(&self) -> impl Iterator<Item = (&str, Duration)> {
        let inside = self.agents.iter().filter(|(_, a)| !a.out);
        inside.filter_map(|(name, a)| Some((title(name), AWAKE.checked_sub(a.last.elapsed())?)))
    }
    pub fn agents(&self) -> Vec<(String, bool)> {
        self.agents.iter().map(|(name, a)| (name.clone(), a.out)).collect()
    }
    pub fn let_in(&mut self, name: &str, open: bool) {
        self.agents.get_mut(name).into_iter().for_each(|a| a.out = !open);
    }
}

const AGAIN: &str = "Read it again, or repeat with --over";

pub fn title(name: &str) -> &str {
    if name.is_empty() { "An agent" } else { name }
}
fn speaks(by: &Author) -> &str {
    match by.kind {
        Who::Agent if by.name.is_empty() => "an agent",
        Who::Agent => &by.name,
        _ => super::who(by),
    }
}
fn item(p: &Project, c: &Change) -> Option<Item> {
    if c.object.is_empty() || c.key.is_empty() && !c.new.is_null() {
        return None;
    }
    let all = p.objects(&c.file)?;
    p.object_item(&all, all.at(&c.object)?)
}
fn meets(theirs: &str, mine: &str, is_part: bool) -> bool {
    let holds = |a: &str, b: &str| a.strip_prefix(b).is_some_and(|rest| rest.is_empty() || rest.starts_with('.'));
    holds(theirs, mine) || holds(mine, theirs) || is_part && theirs.ends_with(&format!(".{mine}"))
}
