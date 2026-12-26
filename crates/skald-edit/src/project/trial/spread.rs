use super::{PlayChange, PlayWhat};
use crate::{
    ThingId, Value,
    project::{Project, query::text},
    text::{Path, key},
};
use anyhow::{Context, Result};

pub struct Spread {
    thing: ThingId,
    path: String,
    pub copies: usize,
}

impl Project {
    pub fn spread(&self, l: &PlayChange) -> Option<Spread> {
        let PlayWhat::Key(path) = &l.what else { return None };
        let path = Path::parse(path).ok().filter(|_| !l.new.is_null())?;
        let (mut chain, mut rest, mut holder) = (vec![], path.parts(), l.thing);
        while let [first, name, more @ ..] = rest
            && first == "set"
            && !more.is_empty()
        {
            let is_it = |t: &ThingId| self.block(*t).is_some_and(|b| text(b, "name") == name);
            holder = self.parts(holder).into_iter().find(is_it)?;
            chain.push(holder);
            rest = more;
        }
        if chain.is_empty() {
            return None;
        }
        let inner = join(rest);
        let between = (1..chain.len()).find_map(|k| {
            let path = self.part_path(&chain[k..], &inner)?;
            self.get(chain[k - 1], &path).map(|_| (k - 1, path))
        });
        let (at, path) = between.unwrap_or((chain.len() - 1, inner));
        let holder = at.checked_sub(1).map_or(l.thing, |k| chain[k]);
        let copies = self.instances(self.get(holder, "prefab")?.as_str()?).len().max(1);
        Some(Spread { thing: chain[at], path, copies })
    }
    pub(super) fn put_spread(&mut self, l: &PlayChange) -> Result<()> {
        let s = self.spread(l).with_context(|| format!("the prefab of {} has no such part any more", l.name))?;
        self.set(s.thing, &s.path, l.new.clone())?;
        let PlayWhat::Key(path) = &l.what else { return Ok(()) };
        let path = Path::parse(path)?;
        for n in (1..=path.len()).rev() {
            let at = join(&path.parts()[..n]);
            let there = self.get(l.thing, &at);
            let is_empty = |v: &Value| v.as_object().is_some_and(|o| o.is_empty());
            if n < path.len() && !there.as_ref().is_some_and(is_empty) {
                break;
            }
            if there.is_some() {
                self.unset(l.thing, &at)?;
            }
        }
        Ok(())
    }
}
fn join(parts: &[String]) -> String {
    parts.iter().map(|p| key(p)).collect::<Vec<_>>().join(".")
}
