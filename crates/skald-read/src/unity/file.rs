//! Die Dateien eines Projekts: welche Kennung (`guid`) zu welcher Datei gehört und was in ihnen steht.
use super::{
    Project,
    yaml::{Thing, things},
};
use crate::project::short;
use anyhow::{Result, bail, ensure};
use std::{
    collections::HashMap,
    fs::File,
    io::Read,
    path::{Path, PathBuf},
    rc::Rc,
};

/// Tiefer liegt nichts in einem Projekt
const DEEP: usize = 40;
/// Mehr Dateien liest niemand
const MOST: usize = 1_000_000;

/// Der Ordner, in dem `Assets` liegt, und was darin durchsucht wird
pub fn roots(path: &Path) -> Vec<PathBuf> {
    let above = path.parent().unwrap_or(Path::new("."));
    match above.ancestors().find(|d| d.join("Assets").is_dir() && d.join("ProjectSettings").is_dir()) {
        Some(root) => vec![root.join("Assets"), root.join("Packages")],
        // Nur ein herausgelöster Teil, etwa ein ausgepacktes Paket. Bis zum obersten Ordner, der noch `.meta` hat
        None => {
            let mut top = above;
            while let Some(up) = top.parent().filter(|_| top.with_added_extension("meta").is_file()) {
                top = up;
            }
            vec![top.into()]
        }
    }
}
/// Alle Kennungen unter diesen Ordnern
pub fn guids(roots: &[PathBuf]) -> HashMap<String, PathBuf> {
    let mut out = HashMap::new();
    let mut todo: Vec<(PathBuf, usize)> = roots.iter().map(|r| (r.clone(), 0)).collect();
    while let Some((dir, deep)) = todo.pop() {
        for e in std::fs::read_dir(&dir).into_iter().flatten().flatten() {
            let (p, name) = (e.path(), e.file_name().to_string_lossy().into_owned());
            match e.file_type() {
                Ok(t) if t.is_dir() && deep < DEEP && !name.starts_with('.') && !name.ends_with('~') => {
                    todo.push((p, deep + 1));
                }
                Ok(t) if t.is_file() && name.ends_with(".meta") && out.len() < MOST => {
                    if let Some(g) = guid(&p) {
                        out.insert(g, p.with_extension(""));
                    }
                }
                _ => {}
            }
        }
    }
    out
}
/// Die Kennung steht in den ersten Zeilen
fn guid(meta: &Path) -> Option<String> {
    let mut b = vec![];
    File::open(meta).ok()?.take(400).read_to_end(&mut b).ok()?;
    let s = String::from_utf8_lossy(&b);
    let g = s.lines().find_map(|l| l.strip_prefix("guid:"))?.trim().to_string();
    Some(g).filter(|g| !g.is_empty())
}
/// Alle Dinge einer Textdatei
pub fn read(p: &Path) -> Result<Vec<Thing>> {
    let b = crate::load(p)?;
    if !b.starts_with(b"%YAML") && !b.starts_with(b"\xef\xbb\xbf%YAML") {
        bail!(
            "it is not stored as text. In Unity choose Edit > Project Settings > Editor > Asset Serialization: \
               Force Text, and save the project"
        );
    }
    let t = things(std::str::from_utf8(&b)?)?;
    ensure!(!t.is_empty(), "it is empty");
    Ok(t)
}
impl Project {
    pub fn file(&mut self, p: &Path) -> Option<Rc<Vec<Thing>>> {
        if let Some(f) = self.files.get(p) {
            return f.clone();
        }
        let new = match read(p) {
            Ok(f) => Some(Rc::new(f)),
            Err(e) => {
                self.stage.lose("These files cannot be read and are left out", format!("{} ({e:#})", short(p)));
                None
            }
        };
        self.files.insert(p.into(), new.clone());
        new
    }
    /// Datei hinter einem Verweis. `None`: Er zeigt in dieselbe Datei, auf etwas von Unity oder ins Leere
    pub fn way(&self, v: &serde_json::Value) -> Option<PathBuf> {
        self.guids.get(v["guid"].as_str()?).cloned()
    }
}
/// Die `.meta` neben einer Datei
pub fn meta(p: &Path) -> String {
    let b = crate::load(&p.with_added_extension("meta")).unwrap_or_default();
    String::from_utf8_lossy(&b).into_owned()
}
