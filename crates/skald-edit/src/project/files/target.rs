use super::{
    super::{
        Named, Project, Use,
        named::{Form, means, part, script_of},
    },
    Shelf, last, parent,
};
use crate::text::{Pattern, Word};
use anyhow::Result;

pub(super) struct Target {
    pub shelf: &'static Shelf,
    pub name: String,
    pub to: Option<String>,
    pub files: Vec<(String, Option<String>)>,
    pub short: String,
    end: String,
    along: bool,
}
pub(super) struct Meaning {
    pub sure: bool,
    pub form: Form,
    pub new: Result<String>,
}

impl Target {
    pub fn new(p: &Project, file: &str, to: Option<&str>) -> Option<Self> {
        let shelf = Shelf::of(file)?;
        let (name, end) = shelf.split(file, |f| p.is_there(f))?;
        let new = match to {
            Some(to) => Some(super::below(to, shelf.dir)?.strip_suffix(end)?.to_string()),
            None => None,
        };
        let short = part(Named::Script, name).filter(|_| shelf.named == Some(Named::Script)).unwrap_or(last(name));
        Some(Self {
            shelf,
            name: name.into(),
            to: new,
            files: vec![(file.into(), to.map(String::from))],
            short: short.into(),
            end: end.into(),
            along: shelf.named == Some(Named::Scene) && p.brings_script(name),
        })
    }
    pub fn is_same(&self, other: &Self) -> bool {
        std::ptr::eq(self.shelf, other.shelf) && self.name == other.name && !self.shelf.with_end
    }
    pub fn words(&self) -> Vec<String> {
        let mut all = vec![self.short.clone(), self.word(), self.path(&self.name)];
        all.extend(self.files.iter().map(|f| f.0.clone()));
        all.extend(self.along.then(|| script_of(&self.name)));
        if self.shelf.beside {
            let names = self.files.iter().map(|f| last(&f.0));
            all.extend(names.flat_map(|n| [n.to_string(), n.split('.').next().unwrap_or(n).to_string()]));
        }
        all.sort();
        all.dedup();
        all
    }
    pub fn stays(&self) -> bool {
        self.to.as_ref() == Some(&self.name)
    }
    pub fn swap(&mut self, name: &str) {
        let (old, new) = (self.path(&self.name), self.path(name));
        for f in &mut self.files {
            f.1 = f.0.strip_prefix(&old).map(|end| format!("{new}{end}"));
        }
        self.to = Some(name.into());
    }
    pub fn plain(&self) -> Meaning {
        Meaning { sure: true, form: Form::Name, new: Ok(self.to.clone().unwrap_or_default()) }
    }
    fn word(&self) -> String {
        self.shelf.word(&self.name, &self.end)
    }
    fn path(&self, name: &str) -> String {
        format!("{}/{name}", self.shelf.dir)
    }
    fn becomes(&self, make: impl Fn(&str) -> String) -> Option<String> {
        self.to.as_deref().map(make)
    }
    pub fn meaning(&self, file: &str, w: &Word, kind: Option<&str>) -> Option<Meaning> {
        let told = |sure: bool, new: Option<String>| {
            Some(Meaning { sure, form: Form::Name, new: Ok(new.unwrap_or_default()) })
        };
        if !w.key {
            if let Some((_, to)) = self.files.iter().find(|f| f.0 == w.text) {
                return told(true, to.clone());
            }
            if w.text == self.path(&self.name) {
                return told(true, self.becomes(|n| self.path(n)));
            }
        }
        let known = kind.filter(|k| super::SHELVES.iter().any(|s| s.asset == *k));
        if let Some(kind) = known {
            let hit = self.shelf.asset == kind && w.text == self.name;
            return if hit { told(true, self.to.clone()) } else { None };
        }
        if let Some(what) = self.shelf.named {
            let (sure, form) = means(what, &self.name, self.along, file, w)?;
            let new = self.to.as_ref().map_or(Ok(String::new()), |to| Use::shaped(form).with(what, to));
            return Some(Meaning { sure, form, new });
        }
        if w.key {
            return None;
        }
        let meant = self.shelf.is_meant(file, w);
        if self.shelf.library {
            let rest = w.text.strip_prefix(&self.name).filter(|r| r.starts_with('/') && meant)?;
            return told(true, self.becomes(|n| format!("{n}{rest}")));
        }
        if self.shelf.beside
            && let Some(new) = self.beside(file, w)
        {
            return told(true, new);
        }
        if w.text != self.word() {
            return None;
        }
        let other = || super::SHELVES.iter().any(|s| !std::ptr::eq(s, self.shelf) && s.is_meant(file, w));
        if !meant && other() {
            return None;
        }
        told(meant || self.shelf.with_end, self.becomes(|n| self.shelf.word(n, &self.end)))
    }
    fn beside(&self, file: &str, w: &Word) -> Option<Option<String>> {
        let key = w.path.last().is_some_and(|k| matches!(k.as_str(), "image" | "normal" | "glow" | "aseprite"));
        if !key || !file.starts_with(self.shelf.dir) {
            return None;
        }
        let bare = |f: &str| {
            let name = last(f);
            if w.text.contains('.') { name.to_string() } else { name.split('.').next().unwrap_or(name).to_string() }
        };
        let (_, to) = self.files.iter().find(|f| parent(&f.0) == parent(file) && bare(&f.0) == w.text)?;
        Some(to.as_deref().map(bare))
    }
    pub fn is_guessed(&self, pattern: &Pattern) -> bool {
        pattern.fits(&self.word()) || pattern.fits(&self.path(&self.name)) || pattern.fits(&self.files[0].0)
    }
}
