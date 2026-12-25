use super::{
    shop::State,
    stock::{Stock, place},
};
use anyhow::Result;
use serde::{Deserialize, Serialize};
use skald_packages::{
    Lock, Locked, Package, Places, Version,
    choose::{Change, Choice, SKALD},
    contents::Contents,
    source::Origin,
};
use std::collections::BTreeMap;

#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct Card {
    pub name: String,
    pub version: Version,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub because: Option<String>,
    #[serde(default, skip_serializing_if = "String::is_empty")]
    pub by: String,
    pub official: bool,
    pub from: String,
    pub brings: BTreeMap<String, u32>,
    pub bytes: u64,
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub uses: Vec<String>,
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub native: Vec<String>,
    pub licence: String,
}

impl Card {
    pub fn of(stock: &Stock, places: &Places, l: &Locked) -> Result<Option<Self>> {
        let official = l.from == Origin::Skald;
        if let Some((listed, p)) = stock.published(l) {
            return Ok(Some(Self {
                name: l.name.clone(),
                version: l.version,
                because: None,
                by: listed.owner.clone(),
                official: official && p.official,
                from: l.from.to_string(),
                brings: p.brings.clone(),
                bytes: p.archive.size,
                uses: p.uses.clone(),
                native: p.native.clone(),
                licence: listed.licence.clone(),
            }));
        }
        let Some(dir) = places.kept(l) else { return Ok(None) };
        let (info, contents) = (Package::open(&dir, &l.name)?.info, Contents::read(&dir)?);
        Ok(Some(Self {
            name: l.name.clone(),
            version: l.version,
            because: None,
            by: info.authors.join(", "),
            official: false,
            from: l.tag.iter().fold(l.from.to_string(), |from, tag| format!("{from} {tag}")),
            brings: contents.brings,
            bytes: contents.bytes,
            uses: contents.all_uses(&info),
            native: info.native,
            licence: info.licence,
        }))
    }
    fn asks(&self, old: Option<&Self>) -> bool {
        let Some(old) = old else { return !self.official };
        let shaders = |c: &Self| c.brings.get("shaders").is_some_and(|n| *n > 0);
        let more = |new: &[String], old: &[String]| new.iter().any(|n| !old.contains(n));
        !self.official
            && (shaders(self) && !shaders(old) || more(&self.uses, &old.uses) || more(&self.native, &old.native))
    }
    fn who(&self) -> String {
        if self.official {
            return format!("by {} (official)", self.by);
        }
        if let Some(address) = self.from.strip_prefix("git ") {
            return format!("from {address}, not checked by Skald");
        }
        let checked = if self.from == SKALD { "" } else { ", not checked by Skald" };
        format!("by {}, from {}{checked}", self.by, place(&self.from))
    }
    fn short(&self) -> String {
        let native = (!self.native.is_empty()).then(|| format!("switches on: {}", self.native.join(", ")));
        let uses = (!self.uses.is_empty()).then(|| format!("uses {}", self.uses.join(", ")));
        let more: Vec<String> = native.into_iter().chain(uses).collect();
        let more = if more.is_empty() { String::new() } else { format!(" ({})", more.join("; ")) };
        format!("{} {}{more}", self.name, self.version)
    }
    fn full(&self, also: &[&Self]) -> String {
        let always = ["scripts", "shaders", "models"];
        let count = |k: &str| self.brings.get(k).copied().unwrap_or_default();
        let some = ["textures", "sounds"].into_iter().filter(|k| count(k) > 0);
        let brings: Vec<String> = always.into_iter().chain(some).map(|k| format!("{} {k}", count(k))).collect();
        let mut out = format!("{} {} {}\n", self.name, self.version, self.who());
        let mut line = |what: &str, text: String| out += &format!("  {what:9}{text}\n");
        line("brings", format!("{}, {}", brings.join(", "), size(self.bytes)));
        if !also.is_empty() {
            line("also", also.iter().map(|c| c.short()).collect::<Vec<_>>().join(", "));
        }
        if !self.native.is_empty() {
            line("turns on", self.native.join(", "));
        }
        line("uses", if self.uses.is_empty() { "nothing outside the game".into() } else { self.uses.join(", ") });
        let licence =
            if self.licence.is_empty() { "none given, so ask before you pass it on" } else { self.licence.as_str() };
        line("licence", licence.into());
        out
    }
}
pub fn new(stock: &Stock, places: &Places, choice: &Choice, direct: &dyn Fn(&str) -> bool) -> Result<Vec<Card>> {
    let mut cards = vec![];
    for p in choice.picked.iter().filter(|p| p.change != Change::Same) {
        let Some(l) = choice.lock.get(&p.name) else { continue };
        if let Some(mut card) = Card::of(stock, places, l)? {
            card.because = if direct(&p.name) { None } else { stock.because(&choice.lock, &p.name) };
            cards.push(card);
        }
    }
    Ok(cards)
}
pub fn asking(stock: &Stock, places: &Places, state: &State, lock: &Lock, cards: &[Card]) -> Result<Vec<String>> {
    let mut names = vec![];
    for card in cards.iter().filter(|c| !c.official) {
        let from = lock.get(&card.name).map(|l| &l.from);
        let old = state.lock.get(&card.name).filter(|old| Some(&old.from) == from);
        let old = old.map(|old| Card::of(stock, places, old)).transpose()?.flatten();
        if card.asks(old.as_ref()) {
            names.push(card.name.clone());
        }
    }
    Ok(names)
}
pub fn text(cards: &[Card]) -> String {
    let find = |name: &str| cards.iter().find(|c| c.name == name);
    let top = |card: &Card| {
        let mut at = card.clone();
        for _ in 0..cards.len() {
            match at.because.as_deref().and_then(find) {
                Some(next) => at = next.clone(),
                None => break,
            }
        }
        at.name
    };
    let alone = |c: &&Card| !c.official || top(c) == c.name;
    let also = |of: &Card| cards.iter().filter(|c| c.name != of.name && top(c) == of.name).collect::<Vec<_>>();
    cards.iter().filter(alone).map(|c| c.full(&also(c))).collect()
}
pub fn size(bytes: u64) -> String {
    match bytes {
        0..100_000 => format!("{} KB", bytes.div_ceil(1000)),
        _ => format!("{:.1} MB", bytes as f64 / 1e6),
    }
}
