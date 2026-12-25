//! Wer nennt es beim Namen? Sicher ist, was an einer Stelle steht, die nur das meinen kann: `scene = "mill"`,
//! `world:load("mill")`. Das gleiche Wort anderswo könnte etwas anderes heißen, darüber entscheidet ein Mensch.
use super::{super::Project, Named, script_of};
use crate::text::{Word, bot_scene, key, words};
use anyhow::{Context, Result, ensure};
use skald_core::files::{Workspace, within};
use std::{collections::BTreeMap, ops::Range, path::Path};

/// Eine Stelle, die etwas beim Namen nennt
#[derive(Clone, Debug, PartialEq)]
pub struct Use {
    pub file: String,
    /// Ab 1
    pub line: u32,
    /// Die Zeile ohne Einrückung
    pub text: String,
    /// Kann nichts anderes meinen
    pub sure: bool,
    at: Range<usize>,
    was: String,
    pub(in crate::project) form: Form,
}
/// Wie der Name dort steht
#[derive(Clone, Copy, Debug, PartialEq)]
pub(in crate::project) enum Form {
    Name,
    /// Der ganze Weg, `scripts/mill.luau`
    File,
    /// Szenen: der Weg zu ihrem Skript
    Script,
    /// Bauteile in `scripts/parts`: ohne den Ordner
    Part,
    /// Links in `paint`: So heißt es am Modell
    Slot,
}
#[derive(Clone, Debug, Default, PartialEq)]
pub struct Uses {
    pub all: Vec<Use>,
    /// Hier steht das Wort auch, aber die Datei lässt sich gerade nicht lesen
    pub unread: Vec<String>,
}
impl Uses {
    pub fn sure(&self) -> impl Iterator<Item = &Use> {
        self.all.iter().filter(|u| u.sure)
    }
}

impl Project {
    /// Alle Stellen des Spiels, die es beim Namen nennen. Es gilt der Stand dieses Projekts, auch der ungespeicherte
    pub fn uses(&self, what: Named, name: &str) -> Uses {
        let mut out = Uses::default();
        let along = what == Named::Scene && self.brings_script(name);
        let short = part(what, name).unwrap_or(name);
        for file in self.every_text() {
            let Some(text) = self.now(&file).filter(|t| t.contains(short)) else { continue };
            // Ein Paket kennt die Namen des Spiels nicht
            let own = !file.starts_with("packages/");
            let mut add = |at: Range<usize>, sure: bool, form: Form| {
                out.all.push(Use { form, ..Use::at(&file, &text, at, sure && own) });
            };
            if what == Named::Scene
                && file.ends_with(".luau")
                && let Some((at, _)) = bot_scene(&text).filter(|b| b.1 == name)
            {
                add(at, true, Form::Name);
            }
            match words(&file, &text, name) {
                Ok(all) => {
                    for w in all {
                        if let Some((sure, form)) = means(what, name, along, &file, &w) {
                            add(w.at, sure, form);
                        }
                    }
                }
                Err(_) => out.unread.push(file),
            }
        }
        out
    }
    /// Namen von allem dieser Art im Spiel, auch was noch nicht gespeichert ist
    pub fn named(&self, what: Named) -> Vec<String> {
        let mut all: Vec<String> = if what == Named::Material {
            let tables = self.material_files().into_iter().filter_map(|f| self.now(&f)?.parse::<toml::Table>().ok());
            tables.flat_map(|t| t.into_iter().map(|(name, _)| name)).collect()
        } else {
            let files = self.every_text();
            let own = files.iter().filter_map(|f| Named::of_file(f)).filter(|n| n.0 == what);
            own.map(|n| n.1.to_string()).collect()
        };
        all.sort();
        all.dedup();
        all
    }
    /// Zieht mit der Szene ein Skript um? Nur, wenn sie kein anderes nennt
    pub(in crate::project) fn brings_script(&self, scene: &str) -> bool {
        let own = script_of(scene);
        let main = self.now(&format!("scenes/{scene}.toml")).unwrap_or_default();
        let says = main.parse::<toml::Table>().ok().and_then(|t| Some(t.get("script")?.as_str()?.to_string()));
        self.now(&own).is_some() && says.is_none_or(|s| s == own)
    }
    /// Text einer Datei, ob offen oder nicht. `None`: gibt es nicht
    pub(in crate::project) fn now(&self, file: &str) -> Option<String> {
        match self.files.get(file) {
            Some(f) => (!f.is_gone()).then(|| f.text()),
            None => {
                let path = within(&self.game, file).ok()?;
                Some(std::fs::read_to_string(path).ok()?.replace("\r\n", "\n"))
            }
        }
    }
    /// Alle Dateien des Spiels, in denen ein Name stehen kann, sortiert
    pub(in crate::project) fn every_text(&self) -> Vec<String> {
        let mut all: Vec<String> = self.files().map(String::from).collect();
        walk(&self.game, "", &mut all);
        all.sort();
        all.dedup();
        all.retain(|f| self.files.get(f).is_none_or(|f| !f.is_gone()));
        all
    }
    /// An diesen Stellen den neuen Namen einsetzen. Sie müssen noch so dastehen, wie [`Self::uses`] sie fand
    pub(super) fn say(&mut self, what: Named, to: &str, at: &[Use]) -> Result<()> {
        let all: Vec<_> = at.iter().map(|u| Ok((u, u.with(what, to)?))).collect::<Result<_>>()?;
        self.put_words(all)
    }
    pub(in crate::project) fn put_words(&mut self, at: Vec<(&Use, String)>) -> Result<()> {
        let mut files: BTreeMap<&str, Vec<(&Use, String)>> = BTreeMap::new();
        at.into_iter().for_each(|u| files.entry(&u.0.file).or_default().push(u));
        for (file, mut all) in files {
            self.open(file)?;
            let mut text = self.text(file).with_context(|| format!("{file} is not open"))?;
            all.sort_by_key(|u| std::cmp::Reverse(u.0.at.start));
            all.dedup_by_key(|u| u.0.at.start);
            for (u, new) in all {
                let same = text.get(u.at.clone()) == Some(u.was.as_str());
                ensure!(same, "{file}:{} was changed in the meantime, look for the uses again", u.line);
                text.replace_range(u.at.clone(), &u.quoted(&new));
            }
            self.set_text(file, &text)?;
        }
        Ok(())
    }
}
impl Use {
    pub(in crate::project) fn at(file: &str, text: &str, at: Range<usize>, sure: bool) -> Self {
        let from = text[..at.start].rfind('\n').map_or(0, |n| n + 1);
        let line = text[..at.start].matches('\n').count() as u32 + 1;
        let whole = text[from..].lines().next().unwrap_or_default().trim().to_string();
        let was = text[at.clone()].to_string();
        Self { file: file.into(), line, text: whole, sure, at, was, form: Form::Name }
    }
    pub(in crate::project) fn shaped(form: Form) -> Self {
        Self { form, ..Self::at("", "", 0..0, false) }
    }
    /// Steht links in `paint` und meint, wie es am Modell heißt
    pub(super) fn is_slot(&self) -> bool {
        self.form == Form::Slot
    }
    /// Was danach dort steht
    pub(in crate::project) fn with(&self, what: Named, to: &str) -> Result<String> {
        Ok(match self.form {
            Form::Name | Form::Slot => to.to_string(),
            Form::File => what.file(to).unwrap_or_else(|| to.into()),
            Form::Script => script_of(to),
            Form::Part => part(what, to)
                .context("Building blocks have to stay in scripts/parts, only there scenes find them")?
                .to_string(),
        })
    }
    fn quoted(&self, new: &str) -> String {
        let quote = self.was.chars().next().filter(|c| matches!(*c, '"' | '\'' | '`'));
        match quote {
            Some(q) => format!("{q}{new}{q}"),
            None if self.file.ends_with(".luau") && new.contains(['-', '/']) => format!("[\"{new}\"]"),
            None => key(new),
        }
    }
}
/// `scripts/parts/door.luau` ist in Szenen `parts.door`
pub(in crate::project) fn part(what: Named, name: &str) -> Option<&str> {
    name.strip_prefix("parts/").filter(|n| what == Named::Script && !n.contains('/'))
}
/// `parts.of(e, "door")` und die anderen, die ein Bauteil nennen
fn parts_call(t: &str) -> bool {
    t.strip_prefix("parts.").is_some_and(|f| matches!(f, "of" | "add" | "remove" | "all"))
}
fn walk(dir: &Path, at: &str, out: &mut Vec<String>) {
    for e in std::fs::read_dir(dir).into_iter().flatten().flatten() {
        let Ok(name) = e.file_name().into_string() else { continue };
        // Bei einem Spiel, das für sich steht, liegen Cache und fertiger Bau im selben Ordner
        if at.is_empty() && !Workspace::is_source(dir, &e.path()) {
            continue;
        }
        let path = if at.is_empty() { name.clone() } else { format!("{at}/{name}") };
        if e.path().is_dir() {
            walk(&e.path(), &path, out);
        } else if [".toml", ".luau", ".talk"].iter().any(|e| name.ends_with(e)) {
            out.push(path);
        }
    }
}
/// Meint dieses Wort das Gesuchte? `along`: Zur Szene gehört ein Skript, das `require` auch nennen kann
pub(in crate::project) fn means(what: Named, name: &str, along: bool, file: &str, w: &Word) -> Option<(bool, Form)> {
    let tail = |t: &str| t.rsplit([':', '.']).next().unwrap_or_default().to_string();
    let mut up = w.path.iter().rev();
    let (last, above) = (up.next().map_or("", String::as_str), up.next().map_or("", String::as_str));
    let (own, over) = (tail(last), tail(above));
    if !w.key && what.file(name).is_some_and(|f| f == w.text) {
        return Some((true, Form::File));
    }
    if !w.key && along && w.text == script_of(name) {
        return Some((true, Form::Script));
    }
    if part(what, name).is_some_and(|s| s == w.text) {
        let named = if w.key { own == "parts" } else { parts_call(last) };
        return named.then_some((true, Form::Part));
    }
    if w.text != name {
        return None;
    }
    if w.key {
        // Links steht, was das Modell mitbringt, und das heißt wie ein Material
        return (what == Named::Material && own == "paint").then_some((true, Form::Slot));
    }
    let own = own.as_str();
    let sure = match what {
        Named::Scene => {
            matches!(own, "scene" | "scenes" | "change_scene")
                || last.ends_with(":load")
                || last.ends_with(":prepare")
                || file == "game.toml" && w.path.len() == 1 && own == "start"
                || along && own == "require"
        }
        Named::Script => own == "require",
        Named::Prefab => {
            // Auf einer Karte steht links, wie es dort heißt
            matches!(own, "prefab" | "prefabs" | "preload") || over == "things" && file.starts_with("scenes/")
        }
        Named::Material => match own {
            // Hier ist es ein Stoff für Klang und Staub
            "material" => {
                !matches!(over.as_str(), "collider" | "ragdoll" | "rope")
                    && !matches!(file, "fabrics.toml" | "breakables.toml" | "impacts.toml")
            }
            "surface" => file.starts_with("lands/"),
            "materials" | "decal" | "inside" => true,
            _ => over == "paint" || over == "materials" || last.ends_with(":shade"),
        },
    };
    Some((sure, Form::Name))
}
