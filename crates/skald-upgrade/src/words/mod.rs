mod code;
mod files;
mod hero;
mod list;
mod place;
mod tables;

pub use files::{is_sound, programs};

use crate::{
    plan::{Files, close, open},
    script::Code,
    text::Page,
};
use anyhow::{Result, ensure};
use list::*;
use std::collections::{BTreeMap, BTreeSet};

pub struct Told {
    fights: bool,
    names: BTreeSet<String>,
}
pub struct Note {
    pub file: String,
    pub at: usize,
    pub line: u32,
    pub why: String,
}
pub struct Spoken {
    pub files: Files,
    pub was: BTreeMap<String, String>,
    pub notes: Vec<Note>,
}

pub fn words(files: &Files) -> Result<Spoken> {
    let mut pages = BTreeMap::new();
    for (file, bytes) in files.iter().filter(|(f, _)| !f.starts_with("packages/")) {
        if file.ends_with(".toml") || file.ends_with(".luau") {
            pages.insert(file.clone(), Page::new(&open(file, bytes)?.0));
        }
    }
    let told = Told { fights: pages.iter().any(|(f, page)| fights(f, &page.text)), names: hero::names(&pages) };
    for (file, page) in &mut pages {
        if file.ends_with(".toml") {
            tables::words(page, &told)?;
            continue;
        }
        code::words(page, &told)?;
        if file.starts_with("bots/") {
            code::heads(page)?;
        }
    }
    hero::rename(&mut pages, &told)?;
    let (mut all, mut was, mut notes) = (files.clone(), BTreeMap::new(), vec![]);
    for (file, page) in &pages {
        let (old, shape) = open(file, &files[file])?;
        if old != page.text {
            all.insert(file.clone(), close(&page.text, shape));
        }
        notes.extend(page.spots().map(|(at, why)| Note {
            file: files::moved(file, &told).unwrap_or_else(|| file.clone()),
            at,
            line: page.line(at),
            why: why.into(),
        }));
    }
    for old in files.keys() {
        let Some(new) = files::moved(old, &told) else { continue };
        ensure!(
            !files.contains_key(&new),
            "{old} becomes {new}, but this file exists already. Rename one of the two first"
        );
        if let Some(bytes) = all.remove(old) {
            all.insert(new.clone(), bytes);
        }
        was.insert(new, old.clone());
    }
    Ok(Spoken { files: all, was, notes })
}

fn fights(file: &str, text: &str) -> bool {
    if !file.ends_with(".luau") {
        return false;
    }
    let code = Code::read(text);
    let loads = |module: &str| {
        FIGHTS.iter().any(|f| module.strip_prefix(f).is_some_and(|rest| rest.is_empty() || rest.starts_with('/')))
    };
    (0..code.len()).filter_map(|i| code.string(i)).any(loads)
}

fn note(said: &str, told: &Told) -> Option<String> {
    let is = |what: &str, new: &str| {
        Some(format!("if '{said}' is {what} here, call it '{new}': that is its name since Skald 0.3.0"))
    };
    if let Some(new) = new(EFFECTS, said) {
        return is("an effect of the engine", new);
    }
    if let Some(new) = new(EASE, said) {
        return is("the ease of a motion", new);
    }
    if let Some(front) = said.strip_suffix(WEAPON.0) {
        let engine = !front.is_empty() && !told.names.contains(said);
        return engine.then(|| is("the weapon in the hand of a character", &format!("{front}{}", WEAPON.1))).flatten();
    }
    if !told.fights {
        return None;
    }
    match (new(MARKS, said), new(STATES, said)) {
        (Some(new), _) => is("a marker of a clip", new),
        (_, Some(new)) => is("the state of a fighter", new),
        _ if said == BLOW.0 => is("the sound of a blow", BLOW.1),
        _ => None,
    }
}
