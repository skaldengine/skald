//! Eine Textdatei von Godot mit allem, worauf sie zeigt: andere Dateien (`ext_resource`) und Dinge darin
//! (`sub_resource`).
use super::{
    Project,
    text::{Part, Value, parse},
};
use crate::project::{inside, short};
use anyhow::{Context, Result, ensure};
use std::{
    collections::HashMap,
    path::{Path, PathBuf},
    rc::Rc,
};

pub struct File {
    pub path: PathBuf,
    pub parts: Vec<Part>,
    /// Nummer → Datei. `None`: Sie liegt nicht im Projekt
    pub ext: HashMap<String, Option<PathBuf>>,
    /// Nummer → Stelle in `parts`
    sub: HashMap<String, usize>,
}
/// Ein Ding in einer Datei
pub struct Of {
    pub file: Rc<File>,
    pub part: usize,
    /// Woran man es wiedererkennt
    pub key: (PathBuf, usize),
}
impl File {
    pub fn read(path: &Path, root: &Path) -> Result<Self> {
        let b = crate::load(path)?;
        ensure!(!b.starts_with(b"RSRC"), "it is a binary resource. Save it as text (.tres or .tscn) in Godot");
        let here = || path.display().to_string();
        let parts = parse(std::str::from_utf8(&b).with_context(here)?).with_context(here)?;
        let (mut ext, mut sub) = (HashMap::new(), HashMap::new());
        for (i, p) in parts.iter().enumerate() {
            let id = match p.head.get("id") {
                Some(Value::Number(x)) => x.to_string(),
                Some(Value::Text(s)) => s.clone(),
                _ => continue,
            };
            match p.tag.as_str() {
                "ext_resource" => {
                    let way = p.name("path").strip_prefix("res://");
                    ext.insert(id, way.and_then(|w| inside(root, w)));
                }
                "sub_resource" => {
                    sub.insert(id, i);
                }
                _ => {}
            }
        }
        Ok(Self { path: path.into(), parts, ext, sub })
    }
    /// Aus Godot 3?
    pub fn old(&self) -> bool {
        let format = self.parts.first().and_then(|p| p.head.get("format")).and_then(Value::number);
        format.is_some_and(|x| x < 3.0)
    }
    /// Welche Art von Ding ein Abschnitt beschreibt
    pub fn kind(&self, part: usize) -> &str {
        let p = &self.parts[part];
        // Eine Datei mit nur einem Ding sagt es in ihrer ersten Zeile
        if p.tag == "resource" { self.parts[0].name("type") } else { p.name("type") }
    }
    /// Name eines Dings: seine Nummer, oder der Name der Datei, wenn es darin allein steht
    pub fn name_of(&self, p: &Part) -> String {
        match p.name("id") {
            "" => self.path.file_stem().unwrap_or_default().to_string_lossy().into_owned(),
            id => id.into(),
        }
    }
    pub fn called(&self, part: usize) -> String {
        match self.parts[part].name("id") {
            "" => short(&self.path),
            id => format!("{id} in {}", short(&self.path)),
        }
    }
}
impl Project {
    /// Eine Textdatei, nur einmal gelesen
    pub fn file(&mut self, p: &Path) -> Option<Rc<File>> {
        if let Some(f) = self.files.get(p) {
            return f.clone();
        }
        let new = match File::read(p, &self.root) {
            Ok(f) => Some(Rc::new(f)),
            Err(e) => {
                self.stage.lose("These files cannot be read and are left out", format!("{} ({e:#})", short(p)));
                None
            }
        };
        self.files.insert(p.into(), new.clone());
        new
    }
    /// Das Ding hinter einem Verweis, in derselben oder in einer eigenen Textdatei
    pub fn of(&mut self, f: &Rc<File>, v: &Value) -> Option<Of> {
        let (outside, id) = v.link()?;
        let (file, part) = if outside {
            let way = f.ext.get(&id)?.clone()?;
            let file = self.file(&way)?;
            let part = file.parts.iter().position(|p| p.tag == "resource")?;
            (file, part)
        } else {
            (f.clone(), *f.sub.get(&id)?)
        };
        let key = (file.path.clone(), part);
        Some(Of { file, part, key })
    }
    /// Der Weg hinter einem Verweis auf eine eigene Datei
    pub fn way(f: &File, v: &Value) -> Option<PathBuf> {
        v.link().filter(|l| l.0).and_then(|l| f.ext.get(&l.1)?.clone())
    }
}
