use super::index::{Index, Kind, Thing, join};
use crate::text::items;

pub type Way = Vec<String>;

pub const MOVES: [&str; 6] = ["fast", "gravity", "drag", "spin_drag", "lock", "center"];
const ENGINE: [&str; 46] = [
    "name",
    "prefab",
    "set",
    "without",
    "root",
    "object",
    "active",
    "pos",
    "rot",
    "scale",
    "ground",
    "at",
    "visible",
    "tags",
    "save",
    "glow",
    "snow",
    "tint",
    "dirt",
    "dirt_color",
    "paint",
    "shade",
    "wind",
    "far",
    "rt",
    "rt_detail",
    "shelter",
    "channels",
    "mark",
    "model",
    "character",
    "car",
    "sprite",
    "body",
    "body2d",
    "collider",
    "vehicle",
    "wheel",
    "light",
    "camera",
    "fire",
    "effect",
    "sound",
    "climb",
    "ladder",
    "rope",
];
const MORE: [&str; 4] = ["boat", "plane", "breaks", "falls"];

pub fn part_name(name: &str) -> String {
    let taken = ENGINE.contains(&name) || MORE.contains(&name);
    if taken { format!("part_{name}") } else { name.into() }
}

#[derive(PartialEq, Debug)]
pub enum To {
    Way(Way),
    Say(Way, String),
    Open,
    Gone,
    Never(String),
}
fn way(first: &[&str], rest: &[String]) -> Way {
    first.iter().map(|s| s.to_string()).chain(rest.iter().cloned()).collect()
}
pub fn zero(raw: &str) -> bool {
    raw.parse::<f64>().is_ok_and(|v| v <= 0.0)
}

pub struct Ways<'a> {
    pub index: &'a Index,
    pub kind: Kind,
    pub prefab: Option<&'a str>,
    pub heavy: bool,
}
impl Ways<'_> {
    pub fn to(&self, old: &[String], raw: &str) -> To {
        if self.prefab.is_some() && old.first().is_some_and(|w| w == "set") {
            return self.set(self.prefab.unwrap_or_default(), "", &old[1..], raw);
        }
        match self.kind {
            Kind::Light => match old.first().map(String::as_str) {
                Some("name" | "pos" | "group") => To::Way(old.to_vec()),
                _ => To::Way(way(&["light"], old)),
            },
            Kind::Object | Kind::Place => thing(old, raw, self.heavy, false),
            Kind::Copy | Kind::Other => To::Way(old.to_vec()),
        }
    }
    fn set(&self, prefab: &str, above: &str, old: &[String], raw: &str) -> To {
        let Some((child, rest)) = old.split_first() else { return To::Open };
        let Some(known) = self.index.prefabs.get(prefab) else {
            let path = join(above, child);
            return if rest.is_empty() { To::Open } else { under(&path, thing(rest, raw, true, true)) };
        };
        let Some(Thing { kind, new, prefab: inner, .. }) = known.find(child) else {
            return To::Never(format!("the prefab '{prefab}' has nothing called '{child}'"));
        };
        let path = join(above, new);
        let Some(first) = rest.first() else { return To::Open };
        let put = |to: To| under(&path, to);
        match (kind, first.as_str()) {
            (Kind::Copy, "set") => self.set(inner.as_deref().unwrap_or_default(), &path, &rest[1..], raw),
            (Kind::Copy, "without") => To::Gone,
            (_, "name" | "prefab" | "group") => To::Never(format!("a copy cannot change {first} of '{child}'")),
            (Kind::Copy, _) => put(To::Way(rest.to_vec())),
            (Kind::Light, "pos") => put(To::Way(rest.to_vec())),
            (Kind::Light, _) => put(To::Way(way(&["light"], rest))),
            (Kind::Object, _) => put(thing(rest, raw, true, true)),
            _ => To::Never(format!("'{child}' in the prefab '{prefab}' is no object, a copy cannot change it")),
        }
    }
    pub fn dark(&self, child: &str) -> bool {
        let found = self.prefab.and_then(|p| self.index.prefabs.get(p)?.find(child));
        found.is_some_and(|t| t.kind == Kind::Object && !t.shines)
    }
    pub fn without(&self, prefab: &str, above: &str, old: &str) -> Option<String> {
        let found = self.index.prefabs.get(prefab)?.find(old).filter(|t| t.kind.is_object())?;
        Some(join(above, &found.new))
    }
    pub fn copy<'b>(&'b self, prefab: &'b str, above: &str, child: &str) -> Option<(&'b str, String)> {
        let found = self.index.prefabs.get(prefab)?.find(child).filter(|t| t.kind == Kind::Copy)?;
        Some((found.prefab.as_deref()?, join(above, &found.new)))
    }
}

fn under(path: &str, to: To) -> To {
    let set = |w: Way| way(&["set", path], &w);
    match to {
        To::Way(w) => To::Way(set(w)),
        To::Say(w, v) => To::Say(set(w), v),
        other => other,
    }
}
fn thing(old: &[String], raw: &str, heavy: bool, set: bool) -> To {
    let words: Vec<&str> = old.iter().map(String::as_str).collect();
    let table = raw.starts_with('{');
    match words[..] {
        ["parts"] => To::Open,
        ["parts", name, ..] => To::Way(way(&[&part_name(name)], &old[2..])),
        ["mass"] if zero(raw) && set => To::Say(way(&["body"], &[]), "false".into()),
        ["mass"] if zero(raw) => To::Gone,
        ["mass"] => To::Way(way(&["body", "mass"], &[])),
        ["collider"] if table && items(raw, &(0..raw.len())).iter().any(|i| moves(i.names().next())) => To::Open,
        ["collider", key, ..] if moves(Some(key)) => {
            if heavy {
                To::Way(way(&["body"], &old[1..]))
            } else {
                To::Never(format!("collider.{key} did nothing without a mass, a body would make it fall"))
            }
        }
        ["body", ..] => To::Way(way(&["body2d"], &old[1..])),
        _ => To::Way(old.to_vec()),
    }
}
fn moves(key: Option<&str>) -> bool {
    key.is_some_and(|k| MOVES.contains(&k))
}
