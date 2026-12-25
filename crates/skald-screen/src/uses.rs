use crate::{
    Kind, Screen, What,
    check::color,
    key,
    keys::{Is, Key},
    names, screen_key, whole,
};
use std::collections::BTreeSet;
use toml::Value;

#[derive(Clone, Debug, PartialEq)]
pub struct Use {
    pub what: What,
    pub name: String,
    pub block: Option<usize>,
    pub key: &'static str,
    pub line: usize,
}
#[derive(Clone, Debug, PartialEq)]
pub struct Phrase {
    pub key: String,
    pub text: String,
    pub block: usize,
    pub line: usize,
}

struct At {
    block: Option<usize>,
    line: usize,
}
fn gather(at: &At, key: &Key, v: &Value, out: &mut Vec<Use>) {
    let mut add = |what, name: &str| {
        out.push(Use { what, name: name.into(), block: at.block, key: key.name, line: at.line });
    };
    if let Some(t) = v.as_str() {
        let inside = if t.contains('{') { names(t).unwrap_or_default() } else { vec![] };
        inside.iter().for_each(|n| add(What::Value, n));
        match key.is {
            _ if !inside.is_empty() => {}
            Is::Each => add(What::Value, t),
            Is::Call | Is::Back => add(What::Function, t),
            Is::Name(what) => add(what, t),
            Is::Color => color(t).into_iter().for_each(|n| add(What::Color, n)),
            _ => {}
        }
    }
    if let (Is::Table(all), Some(t)) = (key.is, v.as_table()) {
        let inner = t.iter().filter_map(|(k, v)| Some((all.iter().find(|x| x.name == k)?, v)));
        inner.for_each(|(k, v)| gather(at, k, v, out));
    }
}

impl Screen {
    pub fn uses(&self) -> Vec<Use> {
        let mut out = vec![];
        for (k, v) in &self.head {
            let at = At { block: None, line: self.lines.get(k).copied().unwrap_or(1) };
            screen_key(k).into_iter().for_each(|key| gather(&at, key, v, &mut out));
        }
        for (i, b) in self.blocks.iter().enumerate() {
            let narrow = b.values.get("narrow").and_then(Value::as_table);
            let kind = narrow.and_then(|t| Kind::find(t.get("kind")?.as_str()?)).unwrap_or(b.kind);
            for (k, v) in &b.values {
                let at = At { block: Some(i), line: b.line_of(k) };
                key(b.kind, k).into_iter().for_each(|key| gather(&at, key, v, &mut out));
            }
            for (k, v) in narrow.into_iter().flatten() {
                let at = At { block: Some(i), line: b.line_of("narrow") };
                key(kind, k).into_iter().for_each(|key| gather(&at, key, v, &mut out));
            }
        }
        out
    }
    pub fn named(&self, what: What) -> BTreeSet<String> {
        self.uses().into_iter().filter(|u| u.what == what).map(|u| u.name).collect()
    }
    pub fn phrases(&self) -> Vec<Phrase> {
        let mut out = vec![];
        for (block, b) in self.blocks.iter().enumerate() {
            let Some(text) = b.values.get("text").and_then(Value::as_str) else { continue };
            if whole(text).is_some() || text.is_empty() {
                continue;
            }
            let own = || format!("screen.{}.{}", self.name, b.name).replace('/', ".");
            let key = b.values.get("key").and_then(Value::as_str).map_or_else(own, String::from);
            out.push(Phrase { key, text: text.into(), block, line: b.line_of("text") });
        }
        out
    }
}
