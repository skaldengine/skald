use crate::{build::Said, editor::Cx, job::Job, manual::page::Page, toast::Tone};
use egui::Context;
use serde::Deserialize;
use serde_json::Value;
use std::{collections::BTreeMap, mem::take, path::Path, time::SystemTime};

#[derive(Deserialize, Default, Clone)]
#[serde(default)]
pub struct One {
    pub name: String,
    pub version: String,
    pub about: String,
    pub by: String,
    pub official: bool,
    pub licence: String,
    pub from: String,
    pub folder: String,
    pub asked: Option<Value>,
    pub newer: String,
    pub needed_by: Vec<String>,
    pub because: String,
    pub brings: BTreeMap<String, u32>,
    pub bytes: u64,
    pub uses: Vec<String>,
    pub native: Vec<String>,
    pub in_game: bool,
    pub why_not: String,
}
#[derive(Deserialize, Default)]
#[serde(default)]
pub struct Changed {
    pub key: String,
    pub old: Value,
    pub new: Value,
}
#[derive(Deserialize, Default)]
#[serde(default)]
pub struct Told {
    pub packages: Vec<One>,
    pub folders: Vec<One>,
    pub found: Vec<One>,
    pub ask: Vec<One>,
    pub left_out: String,
    pub changed: Vec<Changed>,
    pub removed: Vec<String>,
    pub loaded: Vec<String>,
    pub bots: Vec<String>,
    pub package: String,
    pub read: String,
    pub warnings: Vec<String>,
}
#[derive(Clone, PartialEq, Debug)]
pub struct Order {
    pub what: &'static str,
    pub names: Vec<String>,
    pub flags: Vec<String>,
}
impl Order {
    pub fn new(what: &'static str, name: &str) -> Self {
        Self { what, names: vec![name.into()], flags: vec![] }
    }
    pub fn all(what: &'static str) -> Self {
        Self { what, names: vec![], flags: vec![] }
    }
    pub fn search(words: &str) -> Self {
        Self { names: words.split_whitespace().map(String::from).collect(), ..Self::all("search") }
    }
    pub fn from(game: &Path, place: &str, tag: &str) -> Self {
        let place = place.trim();
        if is_address(place) {
            let order = Self::new("add", place);
            return if tag.trim().is_empty() { order } else { order.with("--tag").with(tag.trim()) };
        }
        let is_folder = place.contains(['/', '\\']) || place.starts_with('.');
        let place = if is_folder { game.join(place).to_string_lossy().into_owned() } else { place.into() };
        Self::new("add", &place)
    }
    pub fn with(mut self, flag: &str) -> Self {
        self.flags.push(flag.into());
        self
    }
    fn args(&self) -> Vec<&str> {
        let flags = self.flags.iter().map(String::as_str);
        let end = (!self.names.is_empty()).then_some("--");
        let names = self.names.iter().map(String::as_str);
        ["package", self.what].into_iter().chain(flags).chain(end).chain(names).collect()
    }
    fn is_search(&self) -> bool {
        self.what == "search"
    }
    fn short(&self) -> String {
        let last = |name: &String| name.trim_end_matches('/').rsplit(['/', '\\']).next().map(String::from);
        self.names.iter().filter_map(last).collect::<Vec<_>>().join(", ")
    }
    pub fn doing(&self) -> String {
        let name = self.short();
        match self.what {
            "search" => "Looking through the lists".into(),
            "add" => format!("Taking {name} into the game"),
            "remove" => format!("Taking {name} out of the game"),
            "own" => format!("Copying {name} into the game"),
            "update" => "Looking for new versions".into(),
            "fetch" => "Loading what is missing".into(),
            "new" => format!("Creating {name}"),
            _ => format!("Checking {name}, its bots play the examples"),
        }
    }
}
pub fn is_address(place: &str) -> bool {
    ["https://", "http://", "ssh://", "git@"].iter().any(|s| place.trim_start().starts_with(s))
}
pub struct Ended {
    pub good: bool,
    pub text: String,
    pub lines: Vec<Said>,
    pub read: String,
    pub still: Option<Order>,
}
#[derive(Default)]
pub struct Packages {
    pub seen: Option<Result<Told, String>>,
    pub found: Option<Told>,
    pub ask: Option<(Order, Vec<One>)>,
    pub last: Option<Ended>,
    pub now: Option<(Order, Job)>,
    pub open: String,
    pub words: String,
    pub place: String,
    pub tag: String,
    pub name: String,
    pub page: Option<Page>,
    pub shown: bool,
    want: Option<Order>,
    look: Option<Job>,
    stand: Option<Stand>,
    behind: bool,
}
type Stand = [Option<SystemTime>; 4];

impl Packages {
    pub fn is_busy(&self) -> bool {
        self.now.is_some() || self.want.is_some()
    }
    pub fn is_behind(&self) -> bool {
        self.behind
    }
    fn looked(&mut self, told: Result<Told, String>) {
        (self.look, self.seen) = (None, Some(told));
        self.behind &= self.stand.is_none();
    }
    pub fn wish(&mut self, order: Order) {
        if !self.is_busy() {
            (self.ask, self.last, self.want) = (None, None, Some(order));
        }
    }
    pub fn again(&mut self) {
        self.stand = None;
    }
}

pub fn step(ctx: &Context, cx: &mut Cx) {
    let all = &mut cx.ed.projects.packages;
    if let Some(job) = &mut all.look
        && let Some((good, out)) = job.done()
    {
        let told = answer(good, &out, &job.err);
        all.looked(told);
    }
    let done = all.now.as_mut().and_then(|(order, job)| {
        let (good, out) = job.done()?;
        Some((order.clone(), answer(good, &out, &job.err)))
    });
    if let Some((order, told)) = done {
        all.now = None;
        finish(cx, order, told);
    }
    if !cx.ed.projects.versions.is_busy()
        && let Some(order) = cx.ed.projects.packages.want.take()
    {
        begin(ctx, cx, order);
    }
    let now = stand(cx);
    let all = &mut cx.ed.projects.packages;
    if take(&mut all.shown) && all.look.is_none() && all.now.is_none() && all.stand != Some(now) {
        all.stand = Some(now);
        match Job::awaited(&cx.ed.root, &cx.ed.game, &["package", "list"], ctx) {
            Ok(job) => cx.ed.projects.packages.look = Some(job),
            Err(e) => cx.ed.projects.packages.looked(Err(format!("{e:#}"))),
        }
    }
}
fn stand(cx: &Cx) -> Stand {
    let game = cx.ed.docs.p.game();
    let all = [game.join("game.toml"), game.join("packages.lock"), game.join("packages"), cx.ed.root.join("packages")];
    all.map(|p| p.metadata().and_then(|m| m.modified()).ok())
}
fn begin(ctx: &Context, cx: &mut Cx, order: Order) {
    if !order.is_search() {
        if cx.ed.docs.p.is_dirty() {
            cx.ed.save();
        }
        if cx.ed.docs.p.is_dirty() || cx.ed.docs.p.is_open() {
            return cx.ed.toasts.add(Tone::Bad, "Not everything could be saved, so no package was touched");
        }
    }
    let start = if order.what == "check" { Job::start } else { Job::awaited };
    match start(&cx.ed.root, &cx.ed.game, &order.args(), ctx) {
        Ok(job) => cx.ed.projects.packages.now = Some((order, job)),
        Err(e) => finish(cx, order, Err(format!("{e:#}"))),
    }
}
fn finish(cx: &mut Cx, order: Order, told: Result<Told, String>) {
    if !order.is_search() {
        cx.ed.disk_changed();
    }
    let clears = matches!(order.what, "add" | "new");
    let all = &mut cx.ed.projects.packages;
    let ended = match told {
        Ok(told) if !told.ask.is_empty() => {
            all.ask = Some((order, told.ask));
            return cx.ed.show.push("packages".into());
        }
        Ok(told) if order.is_search() => return all.found = Some(told),
        Ok(told) => good(&order, told),
        Err(why) => wrong(order, &why),
    };
    if ended.good && clears {
        [&mut all.place, &mut all.tag, &mut all.name].into_iter().for_each(String::clear);
    }
    all.again();
    all.behind = true;
    let tone = if ended.good { Tone::Good } else { Tone::Bad };
    if ended.good {
        log::info!("{}", ended.text)
    } else {
        log::error!("{}", ended.text)
    }
    cx.ed.toasts.add(tone, ended.text.clone());
    cx.ed.projects.packages.last = Some(ended);
}
fn answer(good: bool, out: &str, err: &str) -> Result<Told, String> {
    if let Some(at) = out.find('{').filter(|_| good) {
        return serde_json::from_str(&out[at..]).map_err(|e| format!("The answer cannot be read: {e}"));
    }
    let why = err.rfind("Error: ").map_or(err, |at| &err[at + 7..]).trim();
    Err(if why.is_empty() { "It ended without a reason".into() } else { why.into() })
}
fn good(order: &Order, told: Told) -> Ended {
    let name = order.short();
    let named = |c: &Changed| c.key.strip_prefix("packages.").map(String::from);
    let new: Vec<String> = told.changed.iter().filter_map(named).collect();
    let mut lines = vec![];
    let text = match order.what {
        "add" => format!("{} is in the game", if new.is_empty() { name } else { new.join(", ") }),
        "remove" => format!("{name} is out of the game"),
        "own" => format!("packages/{name} is yours now. Change what you like"),
        "update" if told.changed.is_empty() => "There is nothing newer that fits".into(),
        "update" => {
            let whole = |v: &Value| v.as_str().map_or_else(|| v.to_string(), String::from);
            let moved = told.changed.iter().filter(|c| named(c).is_none());
            lines.extend(moved.map(|c| format!("{}: {} instead of {}", c.key, whole(&c.new), whole(&c.old))));
            "The new versions are in the game".into()
        }
        "fetch" if told.loaded.is_empty() => "Everything is there".into(),
        "fetch" => format!("Loaded: {}", told.loaded.join(", ")),
        "new" => format!("packages/{name} is there, a small package that works"),
        _ => {
            lines.extend((!told.bots.is_empty()).then(|| format!("Played by its bots: {}", told.bots.join(", "))));
            format!("{} is fine", told.package)
        }
    };
    if order.what != "remove" && !told.removed.is_empty() {
        lines.push(format!("No longer needed: {}", told.removed.join(", ")));
    }
    lines.extend(told.warnings);
    Ended { good: true, text, lines: Said::all(&lines.join("\n")), read: told.read, still: None }
}
fn wrong(order: Order, why: &str) -> Ended {
    let used = why.split_once(". Change that first").and_then(|(uses, _)| uses.split_once(": "));
    let (text, lines, still) = match used {
        Some((text, places)) if order.what == "remove" => {
            let text = format!("{text}. Change these places first");
            (text, places.replace(", ", "\n"), Some(order.with("--anyway")))
        }
        _ => {
            let (first, rest) = why.split_once('\n').unwrap_or((why, ""));
            (first.trim_end().into(), rest.into(), None)
        }
    };
    let mut rest = text.chars();
    let text = rest.next().map_or(String::new(), |c| c.to_uppercase().chain(rest).collect());
    Ended { good: false, text, lines: Said::all(&lines), read: String::new(), still }
}

#[cfg(test)]
mod tests;
