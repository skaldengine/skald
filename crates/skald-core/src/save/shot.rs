use super::thing::Thing;
use crate::{scene::EntityDesc, world::World};
use anyhow::Result;
use serde_json::{Map, Value, value::RawValue};
use std::{
    collections::{BTreeMap, BTreeSet},
    sync::Arc,
};

const PLACES: [&str; 2] = ["_world", "_doors"];

type Made = (String, Map<String, Value>, Arc<(EntityDesc, Thing)>);
#[derive(Default)]
pub(super) struct Noted {
    pub out: Map<String, Value>,
    pub made: Vec<Made>,
}
impl Noted {
    pub fn done(self) -> Map<String, Value> {
        let mut out = self.out;
        for (k, mut m, d) in self.made {
            m.insert("new".into(), serde_json::to_value(&d.0).unwrap_or_default());
            out.insert(k, Value::Object(m));
        }
        out
    }
}
enum Page {
    Here(Noted, Map<String, Value>),
    Left([Option<Value>; 2]),
}
pub(crate) struct Shot {
    pub scene: String,
    rest: Map<String, Value>,
    pages: Vec<(String, Page)>,
    anew: bool,
}
#[cfg(test)]
impl Shot {
    pub fn plain(scene: &str, store: Value) -> Self {
        let rest = store.as_object().cloned().unwrap_or_default();
        Self { scene: scene.into(), rest, pages: vec![], anew: false }
    }
}
impl World {
    pub(crate) fn shot(&mut self) -> Shot {
        let anew = !std::mem::replace(&mut self.memory.told, true);
        let mut left = std::mem::take(&mut self.memory.touched);
        if anew {
            let all = PLACES.iter().filter_map(|p| self.store.get(*p)?.as_object());
            left = all.flat_map(|m| m.keys().cloned()).collect();
        }
        let here: BTreeSet<&String> = self.memory.base.keys().collect();
        let pages = here.iter().map(|p| ((*p).clone(), Page::Here(self.note(p), self.doors_of(p))));
        let old = |p: &String| PLACES.map(|what| self.store.get(what)?.get(p).cloned());
        let gone = left.iter().filter(|p| !here.contains(p)).map(|p| (p.clone(), Page::Left(old(p))));
        let pages = pages.chain(gone).collect();
        let now = self.here_now();
        self.keep_sim();
        let rest = self.store.iter().filter(|(k, _)| !PLACES.contains(&&k[..]));
        let mut rest: Map<String, Value> = rest.map(|(k, v)| (k.clone(), v.clone())).collect();
        rest.insert("_here".into(), now);
        self.forget_sim();
        Shot { scene: self.scene_name.clone(), rest, pages, anew }
    }
}
#[derive(Default)]
pub(crate) struct Album {
    pages: BTreeMap<String, [Option<String>; 2]>,
}
fn put(t: &mut String, k: &str, v: &str) -> Result<()> {
    if t.len() > 1 {
        t.push(',');
    }
    t.push_str(&serde_json::to_string(k)?);
    t.push(':');
    t.push_str(v);
    Ok(())
}
impl Album {
    pub fn write(&mut self, s: Shot) -> Result<Box<RawValue>> {
        if s.anew {
            self.pages.clear();
        }
        let text = |v: Option<Value>| v.map(|v| serde_json::to_string(&v)).transpose();
        for (place, page) in s.pages {
            let [things, doors] = match page {
                Page::Here(things, doors) => {
                    [things.done(), doors].map(|m| (!m.is_empty()).then_some(Value::Object(m)))
                }
                Page::Left(parts) => parts,
            };
            self.pages.insert(place, [text(things)?, text(doors)?]);
        }
        self.pages.retain(|_, p| p.iter().any(Option::is_some));
        let mut t = String::from("{");
        for (k, v) in &s.rest {
            put(&mut t, k, &serde_json::to_string(v)?)?;
        }
        for (n, what) in PLACES.iter().enumerate() {
            let mut all = String::from("{");
            for (place, p) in &self.pages {
                if let Some(p) = &p[n] {
                    put(&mut all, place, p)?;
                }
            }
            if all.len() > 1 {
                all.push('}');
                put(&mut t, what, &all)?;
            }
        }
        t.push('}');
        Ok(RawValue::from_string(t)?)
    }
}

#[cfg(test)]
mod tests;
