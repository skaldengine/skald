//! Lange Szenen teilen: nach Abschnitten, Gruppen, Tags und Art, gleiche Dinge zu Zeilen eines `[[place]]`.
use super::{
    Project,
    file::File,
    fresh,
    gather::gathered,
    query::{kind, text},
};
use crate::{Kind, ThingId, ThingKind, text::Block};
use anyhow::{Result, ensure};
use serde::Serialize;
use std::{
    collections::{BTreeMap, BTreeSet},
    sync::Arc,
};

/// Ab so vielen Zeilen, Zeilen von `[[place]]` nicht mitgezählt, gilt eine Datei als zu lang.
pub const LONG: usize = 500;
/// Weniger Zeilen lohnen keine eigene Datei
const SMALL: usize = 12;
/// Sammelt, was sonst nirgends hingehört
const REST: &str = "things";

/// Eine Datei nach dem Teilen
#[derive(Clone, Debug, PartialEq, Serialize)]
pub struct Split {
    pub file: String,
    /// Zeilen ohne die eines `[[place]]`
    pub lines: usize,
    /// Zeilen in `[[place]]`
    pub rows: usize,
}
/// Wohin ein Stück kommt: Name im Ordner der Szene, `None`: bleibt
type Target = Option<String>;

impl Project {
    /// Zeilen einer Datei ohne die eines `[[place]]`, und deren Anzahl
    pub fn length(&self, file: &str) -> (usize, usize) {
        let b = self.files.get(file).map(|f| f.blocks.as_slice()).unwrap_or_default();
        let rows: usize = b.iter().filter_map(|b| b.rows()).map(|r| r.count()).sum();
        (b.iter().map(|b| b.lines()).sum::<usize>() - rows, rows)
    }
    /// Alle Dateien einer Szene, die länger als `max` sind, auf mehrere verteilen und gleiche Dinge zu `[[place]]`
    /// zusammenfassen. Die Welt bleibt dieselbe. Rückgabe: alle Dateien der Szene danach
    pub fn split(&mut self, scene: &str, max: usize) -> Result<Vec<Split>> {
        self.edit(&format!("Split {scene}"), |p| {
            let main = format!("scenes/{scene}.toml");
            for file in p.scene_files(scene) {
                if p.length(&file).0 > max {
                    let dir = if file == main { format!("scenes/{scene}") } else { file.replace(".toml", "") };
                    p.divide(&file, &dir, file == main, max)?;
                }
            }
            let one = |f: String| {
                let (lines, rows) = p.length(&f);
                Split { file: f, lines, rows }
            };
            Ok(p.scene_files(scene).into_iter().map(one).collect())
        })
    }
    fn divide(&mut self, file: &str, dir: &str, main: bool, max: usize) -> Result<()> {
        let soil = self.soil(file);
        let blocks = self.files[file].blocks.clone();
        let sections = blocks.iter().any(|b| heading(b).is_some() && !head(b, main));
        let mut stay = vec![];
        let mut out: BTreeMap<String, Vec<Arc<Block>>> = BTreeMap::new();
        let mut part: Target = None;
        let folders: BTreeSet<&str> =
            blocks.iter().filter(|b| text(b, "name").contains('/')).filter_map(tree).collect();
        for b in &blocks {
            if let Some((short, full)) = heading(b).filter(|_| !head(b, main)) {
                // „Arena“ und „Arena: Bewuchs“ sind zwei Abschnitte
                part = Some(if out.contains_key(&short) { full } else { short });
                if !b.is_thing() {
                    out.entry(part.clone().unwrap()).or_default().push(b.clone());
                    continue;
                }
            }
            let to = if head(b, main) { None } else { target(b, &soil, &part, sections, &folders) };
            match to {
                Some(t) => out.entry(t).or_default().push(b.clone()),
                None => stay.push(b.clone()),
            }
        }
        keep_trees(&blocks, &mut stay, &mut out);
        small_ones(&mut out, &soil);
        self.touch(file);
        self.files.get_mut(file).unwrap().blocks = stay;
        for (name, all) in out {
            let all = gathered(all, &soil, &mut || fresh(&mut self.next))?;
            self.lay_out(dir, &name, all, max)?;
        }
        Ok(())
    }
    /// Stücke in eine neue Datei legen, in mehrere, wenn sie zu lang würde
    fn lay_out(&mut self, dir: &str, name: &str, all: Vec<Arc<Block>>, max: usize) -> Result<()> {
        let mut parts: Vec<Vec<Arc<Block>>> = vec![vec![]];
        let mut n = 0;
        let last: BTreeMap<String, usize> =
            all.iter().enumerate().filter_map(|(i, b)| Some((tree(b)?.to_string(), i))).collect();
        let mut whole = 0;
        for (i, b) in all.into_iter().enumerate() {
            // Die Leerzeile dahinter kommt erst beim Hineinlegen dazu
            let gap = !b.to_text().ends_with("\n\n") as usize;
            let lines = b.lines() + gap - b.rows().map_or(0, |r| r.count());
            let cut = i > whole;
            whole = tree(&b).and_then(|t| last.get(t)).map_or(whole, |l| whole.max(*l));
            if n + lines > max && n > 0 && cut {
                parts.push(vec![]);
                n = 0;
            }
            n += lines;
            parts.last_mut().unwrap().push(b);
        }
        // Mit gleich vielen Stellen bleibt auch nach Namen sortiert die Reihenfolge
        let wide = parts.len().to_string().len();
        for (i, all) in parts.into_iter().enumerate() {
            let base = if i == 0 { format!("{dir}/{name}") } else { format!("{dir}/{name}_{:0wide$}", i + 1) };
            let more = (2..).map(|n| format!("{base}_{n}.toml"));
            let free = |f: &String| !self.files.contains_key(f) && !self.game.join(f).exists();
            let file = std::iter::once(format!("{base}.toml")).chain(more).find(free).unwrap();
            self.touch(&file);
            let root = fresh(&mut self.next);
            self.files.insert(file.clone(), File::empty(&file, root));
            self.put(&file, None, all)?;
        }
        Ok(())
    }
    /// Worauf in dieser Szene etwas wächst: Namen, Tags, Modelle. Die Reihenfolge dieser Dinge entscheidet mit, wo der
    /// Zufall den Bewuchs hinstellt, deshalb bleibt sie erhalten.
    fn soil(&self, file: &str) -> Vec<BTreeSet<String>> {
        let scene = file.trim_start_matches("scenes/").split(['/', '.']).next().unwrap_or_default();
        let mut all: Vec<BTreeSet<String>> = vec![];
        for id in self.scene(scene) {
            let on = self.block(id).filter(|b| b.key == "scatter").and_then(|b| b.values().get("on")?.as_array());
            let on: BTreeSet<String> = on.into_iter().flatten().filter_map(|n| Some(n.as_str()?.into())).collect();
            if on.is_empty() {
                continue;
            }
            // Überschneiden sich zwei, gehören sie zusammen
            let (mut with, rest): (Vec<_>, Vec<_>) = all.into_iter().partition(|a| !a.is_disjoint(&on));
            with.push(on);
            all = rest;
            all.push(with.into_iter().flatten().collect());
        }
        all
    }
}
/// In welche der Mengen aus `soil` gehört dieses Ding?
pub(super) fn grown_on(b: &Block, soil: &[BTreeSet<String>]) -> Option<usize> {
    let tags = b.values().get("tags").and_then(|t| t.as_array()).into_iter().flatten().filter_map(|t| t.as_str());
    let names: Vec<&str> = tags.chain([text(b, "name"), text(b, "model")]).filter(|n| !n.is_empty()).collect();
    soil.iter().position(|s| names.iter().any(|n| s.contains(*n)))
}
/// Bleibt in der Datei, wo es steht
fn head(b: &Block, main: bool) -> bool {
    b.key.is_empty() && b.is_thing() || (main && (kind(b) == Kind::Table || kind(b) == Kind::Thing(ThingKind::Zone)))
}
fn tree(b: &Arc<Block>) -> Option<&str> {
    let name = text(b, "name");
    (b.key == "object" && !name.is_empty()).then(|| name.split('/').next().unwrap_or(name))
}
fn keep_trees(before: &[Arc<Block>], stay: &mut Vec<Arc<Block>>, out: &mut BTreeMap<String, Vec<Arc<Block>>>) {
    let mut home: BTreeMap<String, Target> = BTreeMap::new();
    let lists = std::iter::once((None, &*stay)).chain(out.iter().map(|(name, all)| (Some(name.clone()), all)));
    for (place, b) in lists.flat_map(|(place, all)| all.iter().map(move |b| (place.clone(), b))) {
        let Some(top) = tree(b) else { continue };
        if text(b, "name") == top {
            home.insert(top.into(), place);
        } else {
            home.entry(top.into()).or_insert(place);
        }
    }
    let mut away: Vec<(Target, Arc<Block>)> = vec![];
    let lists = std::iter::once((None, &mut *stay)).chain(out.iter_mut().map(|(name, all)| (Some(name.clone()), all)));
    for (place, all) in lists {
        all.retain(|b| {
            let to = tree(b).and_then(|top| home.get(top)).filter(|to| **to != place);
            away.extend(to.map(|to| (to.clone(), b.clone())));
            to.is_none()
        });
    }
    let order: BTreeMap<*const Block, usize> = before.iter().enumerate().map(|(i, b)| (Arc::as_ptr(b), i)).collect();
    for (to, b) in away {
        let all = match to {
            Some(name) => out.entry(name).or_default(),
            None => &mut *stay,
        };
        all.push(b);
        all.sort_by_key(|b| order.get(&Arc::as_ptr(b)).copied());
    }
    out.retain(|_, all| !all.is_empty());
}
fn target(
    b: &Arc<Block>,
    soil: &[BTreeSet<String>],
    part: &Target,
    sections: bool,
    folders: &BTreeSet<&str>,
) -> Target {
    let group = text(b, "group");
    if !group.is_empty() {
        return Some(group.split('/').map(slug).collect::<Vec<_>>().join("/"));
    }
    if sections {
        return part.clone();
    }
    if let Some(top) = tree(b).filter(|top| folders.contains(top)) {
        return Some(slug(top)).filter(|s| !s.is_empty()).or(Some(REST.into()));
    }
    if !b.is_thing() || (["entity", "object"].contains(&b.key.as_str()) && !text(b, "name").is_empty()) {
        return None;
    }
    if let Some(i) = grown_on(b, soil) {
        return soil[i].first().map(|n| slug(n));
    }
    let tag = b.values().get("tags").and_then(|t| t.get(0)).and_then(|t| t.as_str());
    let name = match (b.key.as_str(), tag) {
        (_, Some(t)) => slug(t),
        ("light", _) => "lights".into(),
        ("water" | "mist", _) => "water".into(),
        ("scatter", _) => "plants".into(),
        ("prefab", _) => "prefabs".into(),
        ("object", _) if !text(b, "prefab").is_empty() => "prefabs".into(),
        _ => REST.into(),
    };
    Some(name)
}
/// Winzige Dateien zusammenlegen, außer dort, wo die Reihenfolge zählt
fn small_ones(out: &mut BTreeMap<String, Vec<Arc<Block>>>, soil: &[BTreeSet<String>]) {
    let few = |b: &Vec<Arc<Block>>| b.len() < 3 && b.iter().map(|b| b.lines()).sum::<usize>() < SMALL;
    let free = |b: &Vec<Arc<Block>>| b.iter().all(|b| b.is_thing() && grown_on(b, soil).is_none());
    let names: Vec<String> = out.iter().filter(|(_, b)| few(b) && free(b)).map(|b| b.0.clone()).collect();
    for n in names.iter().filter(|n| *n != REST) {
        let b = out.remove(n).unwrap();
        out.entry(REST.into()).or_default().extend(b);
    }
}
/// `# ---------- Mühle, Tor und Steg` → `muehle`, und falls es das schon gibt `muehle_tor_und_steg`
fn heading(b: &Block) -> Option<(String, String)> {
    let t = b.to_text();
    let line = |c: char| c == '-' || c == '=';
    let above = t.lines().take_while(|l| l.is_empty() || l.starts_with('#'));
    let l = above.map(|l| l.trim_start_matches(['#', ' '])).find(|l| l.starts_with(line))?;
    let l = l.trim_matches(|c: char| line(c) || c.is_whitespace());
    let name = slug(l.split([':', ',', '.', '(']).next()?);
    (!name.is_empty()).then(|| (name, slug(l)))
}
/// Kleine Buchstaben, Ziffern und `_`, höchstens vier Wörter
fn slug(t: &str) -> String {
    let mut s = String::new();
    for c in t.to_lowercase().chars() {
        match c {
            'ä' => s.push_str("ae"),
            'ö' => s.push_str("oe"),
            'ü' => s.push_str("ue"),
            'ß' => s.push_str("ss"),
            c if c.is_ascii_alphanumeric() => s.push(c),
            _ => s.push(' '),
        }
    }
    s.split_whitespace().take(4).collect::<Vec<_>>().join("_")
}

impl Project {
    /// Eine Datei in gewohnte Form bringen: Vorgaben weg, Schlüssel in fester Reihenfolge, eine Leerzeile zwischen den
    /// Dingen. Wo Kommentare zwischen den Werten stehen, bleibt die Reihenfolge, wie sie ist.
    pub fn format(&mut self, file: &str) -> Result<()> {
        ensure!(self.files.contains_key(file), "{file} is not open");
        self.edit(&format!("Format {file}"), |p| {
            let ids: Vec<ThingId> = p.things(file);
            for id in ids {
                let (k, key) = p.block(id).map(|b| (kind(b), b.key.clone())).unwrap();
                let own = matches!(key.as_str(), "object" | "root");
                let plain: Vec<String> = p
                    .values(id)
                    .and_then(|v| v.as_object())
                    .into_iter()
                    .flatten()
                    .filter(|_| !own)
                    .filter(|(n, v)| crate::schema::default(k, &key, n).is_some_and(|d| crate::schema::equal(&d, v)))
                    .map(|v| v.0.clone())
                    .collect();
                plain.iter().try_for_each(|n| p.unset(id, &crate::text::key(n)))?;
                let last = p.files[file].blocks.last().is_some_and(|b| b.id == id);
                p.change(id, |b| b.tidy(last))?;
            }
            Ok(())
        })
    }
}
