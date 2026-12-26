use super::{At, Fault, look, own};
use crate::{ThingKind, file::File, load::HEAD};
use toml::de::{DeTable, DeValue};

const NEW: [&str; 2] = ["object", "root"];
const OLD: [ThingKind; 4] = [ThingKind::Entity, ThingKind::Light, ThingKind::Prefab, ThingKind::Vehicle];
const MOVES: [&str; 6] = ["fast", "gravity", "drag", "spin_drag", "lock", "center"];
const FLAT: [&str; 12] =
    ["kind", "shape", "size", "offset", "one_way", "shadow", "spin", "buoyancy", "corner", "step", "apart", "push"];
const BOTH: [&str; 18] = [
    "name",
    "group",
    "rows",
    "columns",
    "model",
    "character",
    "car",
    "collider",
    "light",
    "fire",
    "effect",
    "boat",
    "plane",
    "ladder",
    "rope",
    "climb",
    "breaks",
    "sprite",
];

#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub(crate) enum Form {
    Old,
    New,
    Either,
}

fn first<'a>(table: &'a DeTable<'_>, is: impl Fn(&str) -> bool) -> Option<(&'a str, usize)> {
    let mut all: Vec<_> = table.keys().map(|k| (&**k.get_ref(), k.span().start)).filter(|k| is(k.0)).collect();
    all.sort_by_key(|k| k.1);
    all.first().copied()
}
pub(crate) fn form(file: &File, table: &DeTable) -> Result<Form, Fault> {
    let old = first(table, |k| OLD.iter().any(|o| o.key() == k));
    match (first(table, |k| NEW.contains(&k)), old) {
        (Some(_), Some((key, start))) => At { file: file.name.clone(), line: file.line(start) }.fail(format!(
            "[[{key}]] is the old form and cannot stand beside [[object]] in one file. Write it as an [[object]], \
             or move one of them into a file of its own"
        )),
        (Some(_), None) => Ok(Form::New),
        (None, Some(_)) => Ok(Form::Old),
        (None, None) => {
            let places = table.get("place").and_then(|p| p.get_ref().as_array());
            let all = places.into_iter().flat_map(|p| p.iter()).filter_map(|p| p.get_ref().as_table());
            Ok(all.map(of_place).find(|f| *f != Form::Either).unwrap_or(Form::Either))
        }
    }
}
fn of_place(place: &DeTable) -> Form {
    let has = |key: &str| place.contains_key(key);
    let inside = |key: &str, words: &[&str]| {
        let table = place.get(key).and_then(|v| v.get_ref().as_table());
        table.is_some_and(|t| words.iter().any(|w| t.contains_key(*w)))
    };
    if has("prefab") || has("body2d") {
        return Form::New;
    }
    if has("mass") || has("parts") || inside("collider", &MOVES) || inside("body", &FLAT) {
        return Form::Old;
    }
    if has("body") {
        return if has("sprite") { Form::Old } else { Form::New };
    }
    let known = |k: &str| BOTH.contains(&k) || k == "falls" || own().field(k).or(look().field(k)).is_some();
    let component = place.iter().any(|(k, v)| !known(k.get_ref()) && matches!(v.get_ref(), DeValue::Table(_)));
    if component { Form::New } else { Form::Either }
}

pub(super) fn check_rest(file: &File, table: &DeTable, prefab: bool) -> Result<(), Fault> {
    let thing = |k: &str| ThingKind::from_key(k).is_some_and(|t| !(prefab && t == ThingKind::Zone));
    let Some((key, start)) = first(table, |k| !thing(k) && (prefab || !HEAD.contains(&k))) else { return Ok(()) };
    let at = At { file: file.name.clone(), line: file.line(start) };
    if prefab {
        return at.fail(format!("'{key}' does not belong into a prefab, only [root] and things in [[…]] do"));
    }
    let things = ThingKind::ALL.iter().filter(|k| !OLD.contains(k)).map(|k| k.key());
    let all: Vec<&str> = HEAD.into_iter().chain(things).collect();
    at.fail(format!("'{key}' does not exist. Allowed: {}", all.join(", ")))
}
