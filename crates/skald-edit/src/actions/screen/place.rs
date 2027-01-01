use super::{
    one, some,
    write::{spoken, toml, tops},
};
use crate::{
    Project,
    actions::{
        Answer, Args,
        object::{pairs, what},
    },
};
use anyhow::{Context, Result, bail};
use serde_json::{Value, json};
use skald_screen::{Block, Change, Kind, Screen};
use std::collections::BTreeSet;

pub(super) struct Names(BTreeSet<String>);
impl Names {
    pub fn of(s: &Screen) -> Self {
        Self(s.blocks.iter().map(|b| b.name.clone()).collect())
    }
    pub fn join(up: Option<&str>, last: &str) -> String {
        up.map_or_else(|| last.to_string(), |up| format!("{up}/{last}"))
    }
    pub fn free(&mut self, up: Option<&str>, last: &str) -> String {
        let stem = last.trim_end_matches(|c: char| c.is_ascii_digit()).trim_end_matches('_');
        let stem = if stem.is_empty() { last } else { stem };
        let mut all = std::iter::once(last.to_string()).chain((2..).map(|n| format!("{stem}_{n}")));
        let name = all.find_map(|n| Some(Self::join(up, &n)).filter(|n| !self.0.contains(n)));
        let name = name.unwrap_or_default();
        self.0.insert(name.clone());
        name
    }
}
struct Spot {
    up: Option<String>,
    after: Option<String>,
    ends: bool,
}
pub(super) fn before(s: &Screen, i: usize, without: &[usize]) -> Option<String> {
    let brothers = s.children(s.blocks[i].up).take_while(|b| *b != i).filter(|b| !without.contains(b));
    brothers.last().map(|b| s.blocks[b].name.clone())
}
fn spot(s: &Screen, args: &Args, inside: &str, without: &[usize]) -> Result<Option<Spot>> {
    let up = |i: usize| s.blocks[i].up.map(|up| s.blocks[up].name.clone());
    if let Some(next) = args.text("after") {
        let i = one(s, next)?;
        return Ok(Some(Spot { up: up(i), after: Some(s.blocks[i].name.clone()), ends: false }));
    }
    if let Some(next) = args.text("before") {
        let i = one(s, next)?;
        return Ok(Some(Spot { up: up(i), after: before(s, i, without), ends: false }));
    }
    let Some(parent) = args.text(inside) else { return Ok(None) };
    Ok(Some(Spot { up: Some(s.blocks[one(s, parent)?].name.clone()), after: None, ends: true }))
}
pub(super) fn first(kind: Kind) -> &'static [(&'static str, &'static str)] {
    match kind {
        Kind::Text => &[("text", "\"Text\"")],
        Kind::Hint => &[("action", "\"menu_ok\""), ("text", "\"Choose\"")],
        Kind::Button => &[("text", "\"Button\""), ("on", "\"close\"")],
        Kind::Icon => &[("icon", "\"check\"")],
        Kind::Bar => &[("value", "0.5")],
        Kind::List => &[("each", "\"entries\""), ("gap", "8")],
        Kind::Custom => &[("draw", "\"draw\""), ("w", "200"), ("h", "120")],
        Kind::Slot => &[("make", "\"make\"")],
        Kind::Column | Kind::Row | Kind::Grid => &[("gap", "12")],
        Kind::Stack => &[("w", "300"), ("h", "200")],
        Kind::Scroll => &[("w", "300"), ("h", "200"), ("gap", "8")],
        Kind::Panel => &[("pad", "24"), ("gap", "12")],
        Kind::Rule => &[("w", "\"grow\"")],
        Kind::Space => &[("w", "24"), ("h", "24")],
        Kind::Fill | Kind::Image => &[],
    }
}
pub(super) fn read(text: &str) -> Option<toml::Value> {
    format!("v = {text}").parse::<toml::Table>().ok()?.remove("v")
}
const ASIDE: f64 = 24.0;
const ENTRIES: &str = "[{ title = \"First\" }, { title = \"Second\" }, { title = \"Third\" }]";

pub(super) fn add(p: &mut Project, s: &Screen, args: &Args) -> Result<Answer> {
    let mut with = pairs(args);
    let known = || Kind::ALL.iter().map(|k| k.name()).collect::<Vec<_>>().join(", ");
    let word =
        with.remove("kind").with_context(|| format!("say what it is with kind=button. There are {}", known()))?;
    let word = word.as_str().unwrap_or_default();
    let kind = Kind::find(word).with_context(|| format!("there is no kind '{word}', only {}", known()))?;
    let place = spot(s, args, "parent", &[])?;
    let place = place.unwrap_or_else(|| Spot { up: Some(s.blocks[0].name.clone()), after: None, ends: true });
    let mut names = Names::of(s);
    let block = match args.text("name") {
        Some(name) => Names::join(place.up.as_deref(), name.trim()),
        None => names.free(place.up.as_deref(), word),
    };
    let mut changes = vec![Change::Add { block: block.clone(), kind, after: place.after.clone() }];
    if !place.ends && place.after.is_none() {
        changes.push(Change::Order { block: block.clone(), after: None });
    }
    for (key, text) in first(kind).iter().filter(|(k, _)| !with.contains_key(*k)) {
        changes.push(Change::Set { block: block.clone(), key: key.to_string(), value: read(text) });
    }
    for (key, value) in &with {
        changes.push(Change::Set { block: block.clone(), key: key.clone(), value: toml(value)? });
    }
    if kind == Kind::List {
        let each = with.get("each").and_then(Value::as_str).unwrap_or("entries");
        let entry = format!("{block}/entry");
        changes.push(Change::Add { block: entry.clone(), kind: Kind::Text, after: None });
        changes.push(Change::Set { block: entry, key: "text".into(), value: Some("{title}".into()) });
        if s.preview.as_ref().is_some_and(|p| !p.contains_key(each)) {
            changes.push(Change::Preview { key: each.into(), value: read(ENTRIES) });
        }
    }
    p.change_screen(&s.file, &format!("Add the {kind} {block}"), &changes)?;
    Ok(Answer::with("path", json!(block)))
}
pub(super) fn shift(p: &mut Project, s: &Screen, args: &Args) -> Result<Answer> {
    let all = tops(s, some(s, &what(args))?);
    let Some(mut place) = spot(s, args, "to", &all)? else {
        bail!("say where to: --to names the new parent, --before or --after a block beside which it is to stand")
    };
    if place.up.is_none() {
        bail!("a screen has one outermost block, put the others into '{}'", s.blocks[0].name);
    }
    if place.after.as_ref().is_some_and(|a| all.iter().any(|i| s.blocks[*i].name == *a)) {
        bail!("a block cannot stand behind itself");
    }
    let mut names = Names::of(s);
    let (mut changes, mut paths, mut warnings) = (vec![], Vec::<String>::new(), vec![]);
    for b in all.iter().map(|i| &s.blocks[*i]) {
        let same = b.up.map(|up| &s.blocks[up].name) == place.up.as_ref();
        let to = if same { b.name.clone() } else { names.free(place.up.as_deref(), b.last()) };
        if place.ends {
            let up = place.up.as_deref().and_then(|up| s.find(up));
            let last = s.children(up).filter(|i| !all.contains(i)).last();
            place.after = paths.last().cloned().or_else(|| last.map(|i| s.blocks[i].name.clone()));
        }
        if !same {
            changes.push(Change::Rename { block: b.name.clone(), to: to.clone() });
            warnings.extend(spoken(p, &b.name));
        }
        changes.push(Change::Order { block: to.clone(), after: place.after.clone() });
        place.after = Some(to.clone());
        paths.push(to);
    }
    let label = match &paths[..] {
        [one] => format!("Move {one}"),
        all => format!("Move {} blocks", all.len()),
    };
    p.change_screen(&s.file, &label, &changes)?;
    Ok(Answer { warnings, ..Answer::with("paths", json!(paths)) })
}
fn beside(b: &Block, new: &str, by: f64) -> Vec<Change> {
    if !b.values.contains_key("anchor") {
        return vec![];
    }
    let set = |key: &str, value| Change::Set { block: new.into(), key: key.into(), value };
    let moved = |key: &str| {
        let v = b.get(key)?;
        let v = v.as_float().or_else(|| v.as_integer().map(|n| n as f64))? + by;
        Some(set(key, Some(if v == v.trunc() { (v as i64).into() } else { v.into() })))
    };
    ["x", "y"].into_iter().filter_map(moved).chain([set("room", None)]).collect()
}
pub(super) fn copy(p: &mut Project, s: &Screen, args: &Args) -> Result<Answer> {
    let all = tops(s, some(s, &what(args))?);
    let to = args.text("to").map(|to| one(s, to)).transpose()?.map(|i| s.blocks[i].name.clone());
    if to.is_none() && all.contains(&0) {
        bail!("'{}' is the outermost block, and a screen has only one", s.blocks[0].name);
    }
    let count = args.number("count").map_or(1, |n| n.clamp(1.0, 200.0) as usize);
    let mut names = Names::of(s);
    let (mut changes, mut paths) = (vec![], Vec::<String>::new());
    for i in &all {
        let b = &s.blocks[*i];
        let up = to.clone().or_else(|| b.up.map(|up| s.blocks[up].name.clone()));
        let mut last = b.name.clone();
        for nr in 1..=count {
            let new = names.free(up.as_deref(), b.last());
            changes.push(Change::Copy { block: last.clone(), to: new.clone() });
            changes.extend(beside(b, &new, nr as f64 * ASIDE));
            paths.push(new.clone());
            last = new;
        }
        let firsts = s.below(*i).into_iter().map(|i| &s.blocks[i]).filter(|b| b.values.contains_key("first"));
        for rest in firsts.map(|f| &f.name[b.name.len()..]) {
            let own = paths[paths.len() - count..].iter().map(|new| format!("{new}{rest}"));
            changes.extend(own.map(|block| Change::Set { block, key: "first".into(), value: None }));
        }
    }
    let label = match &all[..] {
        [i] => format!("Copy {}", s.blocks[*i].name),
        all => format!("Copy {} blocks", all.len()),
    };
    p.change_screen(&s.file, &label, &changes)?;
    Ok(Answer::with("paths", json!(paths)))
}
