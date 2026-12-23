//! Eigene Tabellen eines Spiels, etwa Waffen: welche Modelle darin stehen.
use super::Assets;
use anyhow::{Result, ensure};
use std::collections::BTreeSet;

/// Alle Texte einer Tabelle, egal wie tief
fn words(v: &toml::Value, out: &mut BTreeSet<String>) {
    match v {
        toml::Value::String(s) => drop(out.insert(s.clone())),
        toml::Value::Array(a) => a.iter().for_each(|v| words(v, out)),
        toml::Value::Table(t) => t.values().for_each(|v| words(v, out)),
        _ => {}
    }
}
impl Assets {
    /// `preload` mit Dateien darin: `weapons/smg` und `weapons/*` stehen für alles, was diese Tabellen an Modellen und
    /// Figuren nennen
    pub fn unfold<'a>(&self, names: impl Iterator<Item = &'a String>) -> Result<BTreeSet<String>> {
        let mut out = BTreeSet::new();
        let chars = self.characters()?;
        for n in names {
            let Some((dir, file)) = n.rsplit_once('/').filter(|_| !self.cook.has_mesh(n)) else {
                out.insert(n.clone());
                continue;
            };
            let files = if file == "*" { self.list(dir, "toml") } else { vec![file.into()] };
            ensure!(!files.is_empty(), "preload: there is no file in {dir}/");
            for f in files {
                let t: toml::Value = self.toml(&format!("{dir}/{f}.toml"))?;
                let mut all = BTreeSet::new();
                words(&t, &mut all);
                out.extend(all.into_iter().filter(|w| self.cook.has_mesh(w) || chars.contains(w)));
            }
        }
        Ok(out)
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn finds_every_word() {
        let mut o = BTreeSet::new();
        let t = "a = \"x\"\n[b]\nc = [\"y\", { d = \"z\", e = 3 }]".parse::<toml::Table>().unwrap();
        words(&toml::Value::Table(t), &mut o);
        assert_eq!(o.into_iter().collect::<Vec<_>>(), ["x", "y", "z"]);
    }
}
