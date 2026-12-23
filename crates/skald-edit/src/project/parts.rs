//! Teile eines Prefabs an einem einzelnen Exemplar, auch in Prefabs, die in Prefabs stecken. Eine Kette von Dingen
//! führt hin: zuerst das Teil in der Datei des Prefabs, dann das Teil in dessen Prefab, …
use super::{Project, query::text};
use crate::{ThingId, Value, json, text::key};
use anyhow::{Context, Result};

impl Project {
    /// Dinge in der Datei des Prefabs, das dieses `[[prefab]]` hinstellt
    pub fn parts(&self, instance: ThingId) -> Vec<ThingId> {
        let Some(b) = self.block(instance).filter(|b| b.list && b.key == "prefab") else { return vec![] };
        let all = self.things(&format!("prefabs/{}.toml", text(b, "prefab")));
        all.into_iter().filter(|t| self.block(*t).is_some_and(|b| b.list)).collect()
    }
    /// Weg zum Schlüssel eines Teils am Exemplar: `set.house.set.oven.glow`. `None`: Eines hat noch keinen Namen
    pub fn part_path(&self, chain: &[ThingId], path: &str) -> Option<String> {
        let mut s = String::new();
        for t in chain {
            let name = text(self.block(*t)?, "name");
            if name.is_empty() {
                return None;
            }
            s += &format!("set.{}.", key(name));
        }
        Some(s + path)
    }
    /// Was für dieses Teil gilt, solange das Exemplar selbst nichts anderes sagt: der Wert in seiner Datei, oder was
    /// ein Prefab dazwischen daran ändert
    pub fn part_value(&self, chain: &[ThingId], path: &str) -> Option<Value> {
        let last = *chain.last()?;
        let outer = (1..chain.len()).find_map(|k| self.get(chain[k - 1], &self.part_path(&chain[k..], path)?));
        outer.or_else(|| self.value(last, path))
    }
    /// Fehlt dieses Teil an diesem Exemplar?
    pub fn part_left_out(&self, instance: ThingId, chain: &[ThingId]) -> bool {
        let Some((name, path)) = self.without(chain) else { return false };
        self.get(instance, &path).and_then(|v| Some(v.as_array()?.contains(&json!(name)))).unwrap_or(false)
    }
    /// Teil nur an diesem Exemplar weglassen oder wieder hinstellen
    pub fn leave_out(&mut self, instance: ThingId, chain: &[ThingId], out: bool) -> Result<()> {
        let (name, path) = self.without(chain).context("a part needs a name before one instance can go without it")?;
        let old = self.get(instance, &path);
        let mut v: Vec<Value> = old.and_then(|v| v.as_array().cloned()).unwrap_or_default();
        v.retain(|n| *n != json!(name));
        if out {
            v.push(json!(name));
        }
        if v.is_empty() { self.unset(instance, &path) } else { self.set(instance, &path, v.into()) }
    }
    fn without(&self, chain: &[ThingId]) -> Option<(String, String)> {
        let (last, before) = chain.split_last()?;
        let name = text(self.block(*last)?, "name").to_string();
        Some((name.clone(), self.part_path(before, "without")?)).filter(|_| !name.is_empty())
    }
}
