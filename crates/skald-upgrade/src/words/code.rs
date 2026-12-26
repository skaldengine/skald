use super::{
    Told,
    list::*,
    note,
    place::{Place, Script},
};
use crate::{
    script::Sort,
    text::{Edits, Page, Span},
};
use anyhow::Result;

const CROWD: &str = "skald/crowd";
const OPEN: &str = "crowd.walk gets a table from elsewhere here: its keys punkte, halt, blick and ende are called \
    points, stops, look and done now";

pub fn words(page: &mut Page, told: &Told) -> Result<()> {
    let text = page.text.clone();
    let script = Script::read(&text);
    let (mut edits, mut notes) = (Edits::default(), vec![]);
    let mut crowd = script.required(CROWD);
    crowd.push("crowd");
    for i in 0..script.code.len() {
        let at = script.code.all[i].at.clone();
        if script.code.all[i].sort == Sort::Text {
            match turned(&script, i, told) {
                Turned::New(old, new) => edits.put(old, new),
                Turned::Unclear(why) => notes.push((at.start, why)),
                Turned::Same => {}
            }
        } else if i > 1 && script.code.word(i - 1) == "." && crowd.contains(&script.code.word(i - 2)) {
            if script.code.word(i) == LENS.0 {
                edits.put(at, LENS.1);
            } else if script.code.word(i) == "walk" && !walk(&script, i, &mut edits) {
                notes.push((at.start, OPEN.into()));
            }
        }
    }
    notes.into_iter().for_each(|(at, why)| page.note(at, why));
    page.apply(edits)
}
fn walk(script: &Script, i: usize, edits: &mut Edits) -> bool {
    let code = &script.code;
    if code.word(i + 1) != "(" {
        return false;
    }
    for k in i + 2..code.all[i + 1].pair {
        let key = code.word(k + 1) == "=" && matches!(code.word(k - 1), "{" | "," | ";");
        if let Some(new) = code.name(k).and_then(|n| new(WALK, n)).filter(|_| key) {
            edits.put(code.all[k].at.clone(), new);
        }
    }
    code.parts(i + 1).get(1).is_some_and(|(from, _)| code.word(*from) == "{")
}

enum Turned {
    New(Span, String),
    Unclear(String),
    Same,
}
fn turned(script: &Script, i: usize, told: &Told) -> Turned {
    let code = &script.code;
    let at = code.all[i].at.clone();
    let Some(said) = code.string(i) else {
        let end = format!("{}`", WEAPON.0);
        if code.word(i).starts_with('`') && code.word(i).ends_with(&end) {
            return Turned::New(at.end - end.len()..at.end - 1, WEAPON.1.into());
        }
        return Turned::Same;
    };
    let inner = at.start + 1..at.end - 1;
    let place = script.place(i);
    if let Some(new) = named(place, said, script, i, told) {
        return Turned::New(inner, new);
    }
    let other = match place {
        Place::Given(key) | Place::Listed(key) => OTHER_KEYS.contains(&key),
        Place::Called(object, name, _) => matches!(name, "require" | "play") && object != "audio",
        _ => false,
    };
    if other { Turned::Same } else { note(said, told).map_or(Turned::Same, Turned::Unclear) }
}
fn named(place: Place, said: &str, script: &Script, i: usize, told: &Told) -> Option<String> {
    use Place::*;
    if said == HAND.0 {
        return Some(HAND.1.into());
    }
    if let Some(mark) = said.strip_prefix("clip:").filter(|_| told.fights) {
        return new(MARKS, mark).map(|new| format!("clip:{new}"));
    }
    if let Some(front) = said.strip_suffix(WEAPON.0) {
        let joined = front.is_empty() && script.code.word(i.wrapping_sub(1)) == "..";
        let thing = !matches!(place, Given(key) | Listed(key) if OTHER_KEYS.contains(&key) || key == "name");
        let engine = told.names.contains(front) || matches!(place, Called(_, "find", 0));
        let clear = joined || (engine && thing && !told.names.contains(said));
        return clear.then(|| format!("{front}{}", WEAPON.1));
    }
    let word = match place {
        Given("ease") | Compared("ease") => new(EASE, said),
        Given("until") | Compared("name") if told.fights => new(MARKS, said),
        Given("kind" | "effect" | "fx") | Listed("effect" | "fx") | Called("fx", _, 0) => new(EFFECTS, said),
        _ => None,
    };
    let fighter = told.fights && (script.beside(i, "state") || matches!(place, Called(_, "action", 0)));
    if let Some(word) = word.or_else(|| new(STATES, said).filter(|_| fighter)) {
        return Some(word.into());
    }
    let sound = matches!(place, Given("sound" | "swing") | Listed("sound" | "swing") | Called("audio", _, 0));
    blow(said).filter(|_| sound && told.fights)
}

pub fn heads(page: &mut Page) -> Result<()> {
    let (mut edits, mut start) = (Edits::default(), 0);
    for line in page.text.clone().split_inclusive('\n').take(8) {
        let rest = line.trim_start().strip_prefix("--").map_or("", str::trim_start);
        for (old, new) in HEADS {
            if rest.strip_prefix(old).is_some_and(|r| r.trim_start().starts_with(':')) {
                let at = start + line.len() - rest.len();
                edits.put(at..at + old.len(), *new);
            }
        }
        start += line.len();
    }
    page.apply(edits)
}
