use super::Errand;
use anyhow::{Context, Result};
use serde::{Deserialize, Serialize};
use serde_json::{Map, Value, json};
use skald_edit::{
    Item, Project, ThingId,
    actions::{Args, Author, Change, Leave},
};
use std::{
    collections::HashMap,
    path::{Path, PathBuf},
};

const KEPT: usize = 200;

#[derive(Clone, Copy, PartialEq, Eq, Debug, Default, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum Stand {
    #[default]
    Waiting,
    Accepted,
    Rejected,
}
#[derive(Clone, Debug, Default, Serialize, Deserialize)]
#[serde(default)]
pub struct Proposal {
    pub nr: u32,
    pub stand: Stand,
    pub by: Author,
    pub cmd: String,
    args: Map<String, Value>,
    pub label: String,
    pub changed: Vec<Change>,
    pub leave: Vec<Leave>,
    pub large: bool,
    pub why: Option<String>,
    pub about: Vec<String>,
    pub errand: Option<Errand>,
    said: Value,
    #[serde(skip)]
    due: bool,
}
impl Proposal {
    pub fn new(by: Author, cmd: &str, args: Args, label: String, changed: Vec<Change>, large: bool) -> Self {
        Self { by, cmd: cmd.into(), args: args.0, label, changed, large, ..Self::default() }
    }
    pub fn about(self, about: Vec<String>) -> Self {
        Self { about, ..self }
    }
    pub fn sent(self, errand: Errand) -> Self {
        Self { errand: Some(errand), ..self }
    }
    pub fn is_outside(&self) -> bool {
        self.errand.is_some() || self.cmd.starts_with("git.")
    }
    pub fn stands_out(&self) -> bool {
        self.large || self.is_outside()
    }
    pub fn args(&self) -> Args {
        Args(self.args.clone())
    }
    pub fn id(&self) -> String {
        format!("p{}", self.nr)
    }
    pub fn is_open(&self) -> bool {
        self.stand == Stand::Waiting && !self.due
    }
    pub fn can_leave(&self) -> bool {
        let fixed = |c: &Change| c.object.is_empty() || ["", "name", "parent", "file", "order"].contains(&&*c.key);
        self.changed.len() > 1 && self.cmd.starts_with("object.") && !self.changed.iter().any(fixed)
    }
    pub fn leaves(&self, c: &Change) -> bool {
        self.leave.iter().any(|(object, key)| *object == c.object && *key == c.key)
    }
    pub fn elsewhere(&self, scene: &str) -> Option<String> {
        let mut other = None;
        for c in &self.changed {
            let name = c.file.strip_prefix("scenes/")?;
            let name = name.split('/').next().unwrap_or(name).trim_end_matches(".toml");
            if name == scene {
                return None;
            }
            other.get_or_insert(name);
        }
        other.map(Into::into)
    }
    pub fn places(&self) -> Vec<[f32; 3]> {
        let mut out = vec![];
        for c in self.changed.iter().filter(|c| !c.object.contains('/')) {
            match c.key.as_str() {
                "pos" => out.extend([&c.old, &c.new].into_iter().filter_map(point)),
                "" => out.extend([&c.old["pos"], &c.new["pos"]].into_iter().filter_map(point)),
                _ => {}
            }
        }
        out
    }
    fn items(&self, p: &Project) -> Vec<Item> {
        let of = |c: &Change| {
            let file = self.args.get("scene").and_then(Value::as_str).map(scene_file);
            let all = p.objects(file.as_deref().unwrap_or(&c.file))?;
            p.object_item(&all, all.at(&c.object)?)
        };
        self.changed.iter().filter(|c| !c.object.is_empty()).filter_map(of).collect()
    }
}
fn point(v: &Value) -> Option<[f32; 3]> {
    let all: Vec<f32> = v.as_array()?.iter().filter_map(|n| Some(n.as_f64()? as f32)).collect();
    all.try_into().ok()
}
fn scene_file(said: &str) -> String {
    match (said.contains('/'), said.ends_with(".toml")) {
        (true, true) => said.into(),
        (true, false) => format!("{said}.toml"),
        _ => format!("scenes/{said}.toml"),
    }
}

#[derive(Default)]
pub struct Proposals {
    list: Vec<Proposal>,
    dir: Option<PathBuf>,
    last: u32,
    turn: u64,
    seen: Option<(u64, u64)>,
    things: HashMap<ThingId, Author>,
}
impl Proposals {
    pub fn load(dir: PathBuf) -> Self {
        let all = std::fs::read_dir(&dir).into_iter().flatten().flatten().map(|e| e.path());
        let read = |p: PathBuf| serde_json::from_slice::<Proposal>(&std::fs::read(p).ok()?).ok();
        let mut list: Vec<Proposal> =
            all.filter(|p| p.extension().is_some_and(|e| e == "json")).filter_map(read).collect();
        list.sort_by_key(|p| p.nr);
        let last = list.last().map_or(0, |p| p.nr);
        Self { list, dir: Some(dir), last, ..Self::default() }
    }
    pub fn add(&mut self, p: Proposal) -> String {
        self.last += 1;
        let p = Proposal { nr: self.last, ..p };
        let id = p.id();
        self.list.push(p);
        self.keep(self.last);
        while self.list.len() > KEPT && self.list[0].stand != Stand::Waiting {
            let old = self.list.remove(0);
            if let Some(dir) = &self.dir {
                std::fs::remove_file(file(dir, old.nr)).ok();
            }
        }
        id
    }
    pub fn open(&self) -> impl Iterator<Item = &Proposal> {
        self.list.iter().filter(|p| p.is_open())
    }
    pub fn waiting(&self) -> impl Iterator<Item = &Proposal> {
        self.list.iter().filter(|p| p.stand == Stand::Waiting)
    }
    pub fn before(&self) -> Vec<(String, Args)> {
        self.waiting().filter(|p| !p.is_outside()).map(|p| (p.cmd.clone(), p.args())).collect()
    }
    pub fn accept(&mut self, all: &[u32]) {
        self.change(all, |p| (p.due, p.why) = (true, None));
    }
    pub fn reject(&mut self, all: &[u32]) {
        self.change(all, |p| p.stand = Stand::Rejected);
    }
    pub fn leave_out(&mut self, nr: u32, c: &Change) {
        let what = (c.object.clone(), c.key.clone());
        self.change(&[nr], |p| match p.leave.iter().position(|l| *l == what) {
            Some(k) => drop(p.leave.remove(k)),
            None => p.leave.push(what.clone()),
        });
    }
    pub fn due(&self) -> Vec<Proposal> {
        self.list.iter().filter(|p| p.due && p.errand.is_none()).cloned().collect()
    }
    pub(super) fn errand(&self) -> Option<&Proposal> {
        self.list.iter().find(|p| p.due && p.errand.is_some())
    }
    pub(super) fn label(&self, nr: u32) -> String {
        self.list.iter().find(|p| p.nr == nr).map(|p| p.label.clone()).unwrap_or_default()
    }
    pub(super) fn said(&mut self, nr: u32, said: Value) {
        self.change(&[nr], |p| p.said = said.clone());
    }
    pub fn done(&mut self, nr: u32) {
        self.change(&[nr], |p| (p.due, p.stand) = (false, Stand::Accepted));
    }
    pub fn fails(&mut self, nr: u32, why: String) {
        self.change(&[nr], |p| (p.due, p.why) = (false, Some(why.clone())));
    }
    pub fn stands(&self) -> impl Iterator<Item = (u32, Stand)> {
        self.list.iter().map(|p| (p.nr, p.stand))
    }
    pub fn tell(&self, id: &str) -> Result<Value> {
        let hit = self.list.iter().find(|p| p.id() == id.trim());
        let p = hit.with_context(|| format!("there is no proposal '{id}', or it is too old"))?;
        let mut out = json!({"proposal": p.id(), "state": p.stand, "what": p.label});
        if !p.leave.is_empty() {
            let left: Vec<String> = p.leave.iter().map(|(object, key)| format!("{object} {key}")).collect();
            out["left_out"] = json!(left);
        }
        if let Some(why) = &p.why {
            out["error"] = json!(why);
        }
        if p.due {
            out["state"] = json!("running");
        }
        if !p.said.is_null() {
            out["answer"] = p.said.clone();
        }
        Ok(out)
    }
    pub fn items(&self, p: &Project, nr: u32) -> Vec<Item> {
        self.list.iter().find(|x| x.nr == nr).map(|x| x.items(p)).unwrap_or_default()
    }
    pub fn turn(&self) -> u64 {
        self.turn
    }
    pub fn asks(&self, t: ThingId) -> Option<&Author> {
        self.things.get(&t)
    }
    pub fn find_things(&mut self, p: &Project) {
        let now = Some((self.turn, p.revision()));
        if self.seen == now {
            return;
        }
        self.seen = now;
        let of = |x: &Proposal| x.items(p).into_iter().map(|i| (i.thing, x.by.clone())).collect::<Vec<_>>();
        self.things = self.open().flat_map(of).collect();
    }
    fn change(&mut self, all: &[u32], f: impl Fn(&mut Proposal)) {
        for nr in all {
            if let Some(p) = self.list.iter_mut().find(|p| p.nr == *nr) {
                f(p);
                self.keep(*nr);
            }
        }
    }
    fn keep(&mut self, nr: u32) {
        self.turn += 1;
        let Some((dir, p)) = self.dir.as_ref().zip(self.list.iter().find(|p| p.nr == nr)) else { return };
        if let Err(e) = crate::files::write_json(&file(dir, nr), p) {
            log::warn!("{e:#}. The proposal {} is only in the open editor", p.id());
        }
    }
}
fn file(dir: &Path, nr: u32) -> PathBuf {
    dir.join(format!("p{nr}.json"))
}

#[cfg(test)]
mod tests {
    use super::*;
    fn one(label: &str) -> Proposal {
        let change = |key: &str| Change { object: "lamp".into(), key: key.into(), ..Change::default() };
        let args = json!({"what": "lamp", "scene": "s"}).into();
        let changed = vec![change("light.power"), change("pos")];
        Proposal::new(Author::agent("Claude"), "object.set", args, label.into(), changed, false)
    }
    #[test]
    fn proposals_outlive_the_editor() {
        let dir = std::env::temp_dir().join(format!("skald_proposals_{}", std::process::id()));
        std::fs::remove_dir_all(&dir).ok();
        let mut all = Proposals::load(dir.clone());
        assert_eq!(["one", "two", "three"].map(|label| all.add(one(label))), ["p1", "p2", "p3"]);
        assert!(one("x").can_leave());
        let pos = one("x").changed[1].clone();
        all.leave_out(3, &pos);
        all.accept(&[1]);
        all.reject(&[2]);
        assert_eq!(all.due().iter().map(|p| p.nr).collect::<Vec<_>>(), [1]);
        all.done(1);
        let mut again = Proposals::load(dir.clone());
        let state = |all: &Proposals, id: &str| all.tell(id).unwrap()["state"].clone();
        assert_eq!(["p1", "p2", "p3"].map(|id| state(&again, id)), ["accepted", "rejected", "waiting"]);
        assert_eq!(again.tell("p3").unwrap()["left_out"], json!(["lamp pos"]));
        assert_eq!((again.open().count(), again.before().len()), (1, 1));
        assert_eq!(again.add(one("four")), "p4");
        assert!(again.tell("p9").unwrap_err().to_string().contains("p9"));
        std::fs::remove_dir_all(dir).ok();
    }
}
