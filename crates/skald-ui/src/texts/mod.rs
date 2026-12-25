//! Texte in allen Sprachen. Jeder Text hat einen Schlüssel und einen Ausgangstext, der dort steht, wo er entsteht
//! (`dialogue/*.talk`, `quests/*.toml`, `texts/<sprache des spiels>.toml`). Übersetzungen stehen in `texts/<sprache>.toml`.
pub mod message;
pub mod plural;
pub mod pseudo;
mod voices;

pub use message::Arg;
pub use voices::silent;

use crate::{Folder, files};
use anyhow::{Context, Result, bail, ensure};
use skald_packages::Packages;
use std::{
    collections::{BTreeMap, HashSet},
    path::PathBuf,
    sync::{Mutex, RwLock},
};

pub type Table = BTreeMap<String, String>;

pub struct Texts {
    dir: PathBuf,
    /// Sprache, in der das Spiel geschrieben ist
    pub source: String,
    /// Alle Sprachen, die das Spiel anbietet
    pub languages: Vec<String>,
    base: Table,
    brought: Table,
    packs: Packages,
    now: RwLock<Now>,
    /// Schon gemeldete Schlüssel ohne Text
    told: Mutex<HashSet<String>>,
}
#[derive(Default)]
struct Now {
    code: String,
    table: Table,
    voices: voices::Voices,
}
/// Ein Text aus einer Sprachdatei: verschachtelte Tabellen werden zu Schlüsseln mit Punkten
pub fn read_table(path: PathBuf) -> Result<Table> {
    parse(&files::read_to_string(&path)?).with_context(|| path.display().to_string())
}
fn parse(text: &str) -> Result<Table> {
    let mut out = Table::new();
    flatten("", &toml::from_str(text)?, &mut out)?;
    Ok(out)
}
fn brought(packs: &Packages, languages: &[&str]) -> Result<Table> {
    let mut out = Table::new();
    for lang in languages.iter().rev() {
        for (at, text) in packs.layers(&format!("texts/{lang}.toml"))? {
            out.extend(parse(&text).with_context(|| at.display().to_string())?);
        }
    }
    Ok(out)
}
fn flatten(at: &str, t: &toml::Table, out: &mut Table) -> Result<()> {
    for (k, v) in t {
        let key = if at.is_empty() { k.clone() } else { format!("{at}.{k}") };
        match v {
            toml::Value::Table(t) => flatten(&key, t, out)?,
            // Leer heißt: noch nicht übersetzt
            toml::Value::String(s) if s.is_empty() => {}
            toml::Value::String(s) => {
                message::parse(s).with_context(|| format!("text '{key}'"))?;
                out.insert(key, s.clone());
            }
            _ => bail!("text '{key}' has to be a string or a table of strings"),
        }
    }
    Ok(())
}
impl Default for Texts {
    fn default() -> Self {
        Self {
            dir: PathBuf::new(),
            source: "en".into(),
            languages: vec!["en".into()],
            base: Table::new(),
            brought: Table::new(),
            packs: Packages::default(),
            now: Default::default(),
            told: Default::default(),
        }
    }
}
impl Texts {
    pub fn load(a: &Folder) -> Result<Self> {
        let source = a.info.language.clone();
        let dir = a.game.join("texts");
        let mut languages = a.info.languages.clone();
        if !languages.contains(&source) {
            languages.insert(0, source.clone());
        }
        for l in &languages {
            files::within(&dir, &format!("{l}.toml")).context("game.toml, languages")?;
        }
        let file = dir.join(format!("{source}.toml"));
        let base = if files::exists(&file) { read_table(file)? } else { Table::new() };
        let packs = a.packs.clone();
        let brought = brought(&packs, &[source.as_str(), "en"])?;
        let (now, told) = Default::default();
        Ok(Self { dir, source, languages, base, brought, packs, now, told })
    }
    pub fn file(&self, lang: &str) -> PathBuf {
        self.dir.join(format!("{lang}.toml"))
    }
    pub fn language(&self) -> String {
        self.now.read().unwrap().code.clone()
    }
    /// Texte der Ausgangssprache aus `texts/`
    pub fn base(&self) -> &Table {
        &self.base
    }
    pub fn brought(&self) -> &Table {
        &self.brought
    }
    /// Sprache wechseln. Die Scheinsprachen `xx` und `xr` gibt es immer
    /// `talks`: Gespräche, zu denen es Aufnahmen geben kann
    pub fn select(&self, code: &str, talks: &[String]) -> Result<()> {
        ensure!(
            self.languages.iter().any(|l| l == code) || pseudo::is(code),
            "the game has no language '{code}'. Available: {}, and for tests xx, xr",
            self.languages.join(", ")
        );
        let f = self.file(code);
        let mut table = Table::new();
        if code != self.source {
            table = brought(&self.packs, &[code])?;
            table.retain(|key, _| !self.base.contains_key(key));
            if files::exists(&f) {
                table.extend(read_table(f)?);
            }
        }
        let game = self.dir.parent().unwrap_or(&self.dir);
        let voices = voices::load(game, talks, code, &self.source);
        *self.now.write().unwrap() = Now { code: code.into(), table, voices };
        Ok(())
    }
    /// Text in der jetzigen Sprache, noch mit Platzhaltern. `source`: Ausgangstext, wenn er nicht in `texts/` steht.
    /// So kann ein Spiel, das nicht englisch geschrieben ist, die Wörter der Bausteine ersetzen.
    pub fn raw(&self, key: &str, source: Option<&str>) -> Option<String> {
        let now = self.now.read().unwrap();
        if let Some(t) = now.table.get(key) {
            return Some(t.clone());
        }
        let own = self.base.get(key).or_else(|| self.brought.get(key));
        let t = own.map(String::as_str).or(source)?;
        Some(if pseudo::is(&now.code) { pseudo::make(&now.code, t) } else { t.into() })
    }
    /// Fertiger Text. Ein Schlüssel ohne Text kommt selbst zurück, damit er auffällt
    pub fn get(&self, key: &str, source: Option<&str>, args: &dyn Fn(&str) -> Option<Arg>) -> String {
        let Some(t) = self.raw(key, source) else {
            if self.told.lock().unwrap().insert(key.into()) {
                log::warn!("texts/{}.toml has no text '{key}'", self.source);
            }
            return key.into();
        };
        if !t.contains(['{', '}']) {
            return t;
        }
        let code = self.language();
        let code = if pseudo::is(&code) { &self.source } else { &code };
        message::parse(&t).map_or(t, |p| message::fill(&p, code, args))
    }
    /// Sprachaufnahme: Datei und Sekunden
    pub fn voice(&self, key: &str) -> Option<(PathBuf, f32)> {
        self.now.read().unwrap().voices.get(key).cloned()
    }
    /// Alle Texte der jetzigen Sprache, um ihre Buchstaben vorab zu zeichnen
    pub fn all(&self) -> Vec<String> {
        let now = self.now.read().unwrap();
        self.base.values().chain(self.brought.values()).chain(now.table.values()).cloned().collect()
    }
}
/// Schlüssel einer Dialogzeile ohne eigene Kennung: bleibt gleich, solange sich der Text nicht ändert
pub fn line_key(who: &str, text: &str) -> String {
    // FNV-1a, damit der Schlüssel auf jedem Rechner derselbe ist
    let h = who
        .bytes()
        .chain([0])
        .chain(text.bytes())
        .fold(0xcbf2_9ce4_8422_2325_u64, |h, b| (h ^ b as u64).wrapping_mul(0x100_0000_01b3));
    let who: String = who.chars().filter(|c| c.is_alphanumeric()).flat_map(char::to_lowercase).collect();
    let who = if who.is_empty() { "line" } else { &who };
    format!("{who}_{:07x}", (h ^ (h >> 32)) & 0xfff_ffff)
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn tables_become_dotted_keys() {
        let t: toml::Table = toml::from_str("[menu]\nstart = 'Start'\nleer = ''\n[menu.sub]\na = 'A'").unwrap();
        let mut out = Table::new();
        flatten("", &t, &mut out).unwrap();
        assert_eq!(out.keys().collect::<Vec<_>>(), ["menu.start", "menu.sub.a"]);
        assert_eq!(line_key("Mara", "Hello"), line_key("Mara", "Hello"));
        assert_ne!(line_key("Mara", "Hello"), line_key("Mara", "Hallo"));
    }
}
