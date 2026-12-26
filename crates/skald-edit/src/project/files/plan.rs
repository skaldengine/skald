use super::{
    super::{Named, Project, Use},
    Shelf, below, last, moved, parent,
    target::Target,
};
use crate::text::{Pattern, bot_scene, words_of};
use skald_core::files::Workspace;
use std::collections::BTreeMap;

#[derive(Clone, Debug)]
pub struct Place {
    pub found: Use,
    pub on: bool,
    pub(super) new: String,
}
impl Place {
    pub fn becomes(&self) -> &str {
        &self.new
    }
}

#[derive(Clone, PartialEq, Eq, PartialOrd, Ord, Debug)]
pub struct Guess {
    pub file: String,
    pub line: u32,
    pub text: String,
    pub name: String,
}

#[derive(Clone, Debug, Default)]
pub struct Plan {
    pub label: String,
    pub moves: Vec<(String, Option<String>)>,
    pub places: Vec<Place>,
    pub guesses: Vec<Guess>,
    pub unread: Vec<String>,
    pub notes: Vec<String>,
    pub refusals: Vec<String>,
    pub copy: bool,
}
impl Plan {
    pub fn sure(&self) -> impl Iterator<Item = &Place> {
        self.places.iter().filter(|p| p.found.sure)
    }
    pub fn goes(&self, path: &str) -> Option<Option<String>> {
        self.moves.iter().find_map(|(from, to)| match to {
            Some(to) => moved(path, from, to).map(Some),
            None => (path == from || below(path, from).is_some()).then_some(None),
        })
    }
    fn refuse(&mut self, why: String) {
        if !self.refusals.contains(&why) {
            self.refusals.push(why);
        }
    }
}

impl Project {
    pub fn every_file(&self, dir: &str) -> Vec<String> {
        let own = |f: &std::path::Path| Workspace::is_source(&self.game, f);
        let all = skald_core::files::walk(self.game.join(dir)).into_iter().filter(|f| own(f));
        let rel = |f: std::path::PathBuf| Some(f.strip_prefix(&self.game).ok()?.to_str()?.replace('\\', "/"));
        all.filter_map(rel).collect()
    }
    pub fn why_not(&self, from: &str, to: &str) -> Option<String> {
        self.may_go(from, to).err().map(|e| format!("{e:#}"))
    }
    pub fn plan_move(&self, items: &[(String, String)]) -> Plan {
        let mut plan = Plan { label: label(items), ..Plan::default() };
        for (from, to) in outer(items) {
            match self.may_go(&from, &to) {
                Ok(()) => {
                    for (from, to) in self.along(&from, Some(to.as_str())) {
                        if plan.moves.iter().any(|m| to.is_some() && m.1 == to && m.0 != from) {
                            plan.refuse(format!("Two files would be called {}", to.clone().unwrap_or_default()));
                        }
                        if let Some(Err(e)) = to.as_deref().map(|to| self.has_room(&from, to)) {
                            plan.refuse(format!("{e:#}"));
                        }
                        if !plan.moves.iter().any(|m| m.0 == from) {
                            plan.moves.push((from, to));
                        }
                    }
                }
                Err(e) => plan.refuse(format!("{e:#}")),
            }
        }
        self.look(&mut plan, None);
        plan
    }
    pub fn plan_delete(&self, items: &[String], instead: Option<&str>) -> Plan {
        let pairs: Vec<(String, String)> = items.iter().map(|f| (f.clone(), String::new())).collect();
        let what = if items.len() == 1 { last(&items[0]).to_string() } else { format!("{} files", items.len()) };
        let mut plan = Plan { label: format!("Delete {what}"), ..Plan::default() };
        for (from, _) in outer(&pairs) {
            match self.may_leave(&from) {
                Ok(()) => {
                    let mut new = self.along(&from, None);
                    new.retain(|m| plan.goes(&m.0).is_none());
                    plan.moves.append(&mut new);
                }
                Err(e) => plan.refuse(format!("{e:#}")),
            }
        }
        self.look(&mut plan, instead);
        let listed = plan.moves.iter().filter_map(|m| self.listed(&m.0));
        let notes = listed.map(|s| format!("The build no longer lists {s} among the scenes it leaves out")).collect();
        plan.notes.extend::<Vec<String>>(notes);
        let start = |p: &Place| p.found.file == "game.toml" && !p.on && p.found.text.starts_with("start");
        if let Some(p) = plan.places.iter().find(|p| p.found.sure && start(p)) {
            let text = format!("The game begins in a scene that would be gone ({}), name another first", p.found.text);
            plan.refuse(text);
        }
        plan
    }
    pub(super) fn along(&self, from: &str, to: Option<&str>) -> Vec<(String, Option<String>)> {
        let mut all = vec![(from.to_string(), to.map(String::from))];
        if self.is_folder(from) {
            return all;
        }
        let Some(t) = Target::new(self, from, to) else { return all };
        let path = |name: &str, end: &str| format!("{}/{name}{end}", t.shelf.dir);
        if t.shelf.named == Some(Named::Scene) {
            let folder = path(&t.name, "");
            if self.is_folder(&folder) {
                all.push((folder, t.to.as_ref().map(|n| path(n, ""))));
            }
            if self.brings_script(&t.name) {
                let script = |n: &str| format!("scripts/{n}.luau");
                all.push((script(&t.name), t.to.as_deref().map(script)));
            }
        } else if !t.shelf.with_end {
            for end in t.shelf.ends {
                let file = path(&t.name, end);
                if file != from && self.is_there(&file) && self.game.join(&file).is_file() {
                    all.push((file, t.to.as_ref().map(|n| path(n, end))));
                }
            }
        }
        all
    }
    fn targets(&self, plan: &Plan) -> Vec<Target> {
        let mut all: Vec<Target> = vec![];
        let mut add = |file: &str, to: Option<&str>| {
            let Some(mut t) = Target::new(self, file, to) else { return };
            match all.iter_mut().find(|o| o.is_same(&t)) {
                Some(o) => o.files.append(&mut t.files),
                None => all.push(t),
            }
        };
        for (from, to) in &plan.moves {
            if !self.is_folder(from) {
                add(from, to.as_deref());
                continue;
            }
            for f in skald_core::files::walk(self.game.join(from)) {
                let rel = f.strip_prefix(&self.game).ok().and_then(|f| f.to_str()).map(|f| f.replace('\\', "/"));
                let Some(rel) = rel else { continue };
                let new = to.as_ref().and_then(|to| moved(&rel, from, to));
                add(&rel, new.as_deref());
            }
        }
        all
    }
    pub(super) fn look(&self, plan: &mut Plan, instead: Option<&str>) {
        let mut targets = self.targets(plan);
        targets.retain(|t| !t.stays());
        if let Some(name) = instead {
            targets.iter_mut().for_each(|t| t.swap(name));
        }
        if targets.is_empty() {
            return;
        }
        let kinds = self.kinds();
        let deletes = plan.moves.iter().any(|m| m.1.is_none());
        let words: Vec<Vec<String>> = targets.iter().map(Target::words).collect();
        let mut found: BTreeMap<(String, usize), Place> = BTreeMap::new();
        for file in self.every_text().into_iter().filter(|f| !f.starts_with("packages/")) {
            let gone = plan.goes(&file) == Some(None);
            let Some(text) = self.now(&file).filter(|_| !gone) else { continue };
            let script = file.ends_with(".luau");
            let hit: Vec<usize> = (0..targets.len()).filter(|i| text.contains(&targets[*i].short)).collect();
            if hit.is_empty() && !script {
                continue;
            }
            let some: Vec<&str> = hit.iter().flat_map(|i| words[*i].iter().map(String::as_str)).collect();
            let Ok(all) = words_of(&file, &text, &some) else {
                plan.unread.push(file);
                continue;
            };
            let mut put = |t: &Target, at: std::ops::Range<usize>, m: super::target::Meaning| {
                let mut found_at = Use::at(&file, &text, at.clone(), m.sure);
                found_at.form = m.form;
                let new = match m.new {
                    Ok(new) => new,
                    Err(e) => return plan.refuse(format!("{e:#}")),
                };
                let place = Place { found: found_at, on: m.sure && t.to.is_some(), new };
                let key = (file.clone(), at.start);
                if m.sure || !found.contains_key(&key) {
                    found.insert(key, place);
                }
            };
            for t in hit.iter().map(|i| &targets[*i]) {
                if t.shelf.named == Some(Named::Scene)
                    && script
                    && let Some((at, _)) = bot_scene(&text).filter(|b| b.1 == t.name)
                {
                    put(t, at, t.plain());
                }
                for w in &all {
                    if deletes && file == "game.toml" && w.path.last().is_some_and(|k| k == "leave_out") {
                        continue;
                    }
                    if let Some(m) = t.meaning(&file, w, kinds.of(w)) {
                        put(t, w.at.clone(), m);
                    }
                }
            }
            for p in all.iter().filter(|_| script).filter_map(|w| Some((w, Pattern::of(&text, w)?))) {
                for t in targets.iter().filter(|t| t.is_guessed(&p.1)) {
                    let at = Use::at(&file, &text, p.0.at.clone(), false);
                    let name = t.name.clone();
                    plan.guesses.push(Guess { file: file.clone(), line: at.line, text: at.text, name });
                }
            }
        }
        plan.places = found.into_values().collect();
        plan.guesses.sort();
        plan.guesses.dedup();
        self.remarks(plan, &targets);
    }
    fn remarks(&self, plan: &mut Plan, targets: &[Target]) {
        for t in targets {
            let base = version_of(&t.name).filter(|_| t.shelf.dir == "sounds");
            if let Some(base) = base.filter(|b| t.to.as_deref().and_then(version_of) != Some(*b)) {
                plan.notes.push(format!(
                    "{} is one of the versions of the sound {base}. Whoever plays {base} no longer gets it",
                    t.name
                ));
            }
            if t.shelf.dir == "shaders" {
                let quoted = [format!("\"{}\"", t.name), format!("\"{}.slang\"", t.name)];
                for f in self.every_file(t.shelf.dir).into_iter().filter(|f| f.ends_with(".slang")) {
                    let text = std::fs::read_to_string(self.game.join(&f)).unwrap_or_default();
                    if quoted.iter().any(|q| text.contains(q)) {
                        plan.notes.push(format!("{f} includes {}, change that line yourself", t.name));
                    }
                }
            }
        }
    }
}
fn version_of(name: &str) -> Option<&str> {
    let (base, number) = name.rsplit_once('_')?;
    (!number.is_empty() && number.chars().all(|c| c.is_ascii_digit())).then_some(base)
}
fn outer(items: &[(String, String)]) -> Vec<(String, String)> {
    let clean = |p: &str| p.trim().replace('\\', "/").trim_matches('/').to_string();
    let all: Vec<(String, String)> = items.iter().map(|(a, b)| (clean(a), clean(b))).collect();
    let inside = |p: &str| all.iter().any(|o| below(p, &o.0).is_some());
    all.iter().filter(|i| !inside(&i.0)).cloned().collect()
}
fn label(items: &[(String, String)]) -> String {
    match items {
        [(from, to)] if parent(from) == parent(to) => format!("Rename {} to {}", last(from), last(to)),
        [(from, to)] => {
            let dir = parent(to);
            format!("Move {} to {}", last(from), if dir.is_empty() { "the top folder" } else { dir })
        }
        _ => format!("Move {} files", items.len()),
    }
}
impl Shelf {
    pub fn title_of(file: &str) -> &'static str {
        Self::of(file).map_or("file", |s| s.title)
    }
}
