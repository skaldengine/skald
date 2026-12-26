use super::{Told, list::*, note};
use crate::text::{Edits, Entry, Page, Span, each, elements};
use anyhow::Result;

pub fn texts(text: &str, value: &Span) -> Vec<(Span, String)> {
    let one = |at: Span| {
        let inner = text.get(at.start + 1..at.end.checked_sub(1)?)?;
        let quoted = text[at.clone()].starts_with(['"', '\'']) && !inner.contains(['\\', '\n', '"', '\'']);
        quoted.then(|| (at.start + 1..at.end - 1, inner.to_string()))
    };
    if text[value.clone()].starts_with('[') {
        return elements(text, value).into_iter().filter_map(one).collect();
    }
    one(value.clone()).into_iter().collect()
}
pub fn every(page: &Page, f: &mut dyn FnMut(&[&str], Span, &str)) {
    for table in page.tables() {
        let head: Vec<String> = table.head.iter().map(|k| k.name.clone()).collect();
        for e in &table.entries {
            each(&page.text, e, &head, &mut |way: &[String], e: &Entry| {
                let way: Vec<&str> = way.iter().map(String::as_str).collect();
                texts(&page.text, &e.value).into_iter().for_each(|(at, said)| f(&way, at, &said));
            });
        }
    }
}

pub fn words(page: &mut Page, told: &Told) -> Result<()> {
    let (mut edits, mut notes) = (Edits::default(), vec![]);
    every(page, &mut |way: &[&str], at: Span, said: &str| {
        let key = way.last().copied().unwrap_or("");
        let above = way.len().checked_sub(2).map_or("", |k| way[k]);
        match turned(key, above, said, told) {
            Some(new) => edits.put(at, new),
            None => notes.extend(note(said, told).filter(|_| !known(key, above)).map(|why| (at.start, why))),
        }
    });
    if told.fights {
        sounds(page).into_iter().for_each(|(at, new)| edits.put(at, new));
    }
    notes.into_iter().for_each(|(at, why)| page.note(at, why));
    page.apply(edits)
}

fn sounds(page: &Page) -> Vec<(Span, String)> {
    let mut all: Vec<(Span, String)> = vec![];
    for table in page.tables() {
        let own = table.entries.iter().map(|e| &e.keys[..]).chain([&[][..]]);
        for way in own.map(|keys| table.head.iter().chain(keys).collect::<Vec<_>>()) {
            let [first, name, ..] = way[..] else { continue };
            let Some(new) = blow(&name.name).filter(|_| first.name == "sound") else { continue };
            let quoted = usize::from(page.text[name.at.clone()].starts_with(['"', '\'']));
            let at = name.at.start + quoted..name.at.end - quoted;
            if !all.iter().any(|(done, _)| *done == at) {
                all.push((at, new));
            }
        }
    }
    all
}
fn turned(key: &str, above: &str, said: &str, told: &Told) -> Option<String> {
    let effect = EFFECT_KEYS.contains(&key) || (above, key) == ("key", "name");
    let mut new = None;
    if key == "ease" {
        new = new.or(self::new(EASE, said));
    }
    if (above, key) == ("event", "name") && told.fights {
        new = new.or(self::new(MARKS, said));
    }
    if effect {
        new = new.or(self::new(EFFECTS, said));
    }
    if let Some(new) = new {
        return Some(new.into());
    }
    if told.fights && (SOUND_KEYS.contains(&key) || key == "files") {
        return blow(said);
    }
    if said == HAND.0 || said.strip_suffix(HAND.0).is_some_and(|front| front.ends_with(':')) {
        return Some(said.replace(HAND.0, HAND.1));
    }
    let name = said.split(':').next()?;
    let front = name.strip_suffix(WEAPON.0).filter(|_| FIGURE_KEYS.contains(&key) && key != "name")?;
    let own = told.names.contains(name) || !told.names.contains(front);
    (!own).then(|| format!("{front}{}{}", WEAPON.1, &said[name.len()..]))
}
fn known(key: &str, above: &str) -> bool {
    OTHER_KEYS.contains(&key) || key == "name" && above != "event"
}
