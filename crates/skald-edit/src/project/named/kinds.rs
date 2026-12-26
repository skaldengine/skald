use super::super::Project;
use crate::text::Word;
use skald_core::{
    scene::object::{Component, Components, Owner, Want},
    script::declared,
};
use std::cell::OnceCell;

const FOLDER: &str = "scripts/components";

pub(in crate::project) struct Kinds<'p> {
    p: &'p Project,
    engine: Components,
    all: OnceCell<Components>,
}
impl Project {
    pub(in crate::project) fn kinds(&self) -> Kinds<'_> {
        Kinds { p: self, engine: Components::engine(), all: OnceCell::new() }
    }
}
impl Kinds<'_> {
    pub fn of(&self, w: &Word) -> Option<&str> {
        let top = matches!(w.path.first()?.as_str(), "object" | "root");
        let at = if w.path.get(1).is_some_and(|k| k == "set") { 3 } else { 1 };
        if w.key || !top || w.path.len() > at + 2 {
            return None;
        }
        let name = w.path.get(at)?;
        let component = self.engine.find(name).or_else(|_| self.all.get_or_init(|| self.read()).find(name)).ok()?;
        match &component.field(w.path.get(at + 1).or(component.main.as_ref())?)?.want {
            Want::Asset(kind) => Some(kind),
            _ => None,
        }
    }
    fn read(&self) -> Components {
        let own = self.p.every_file(FOLDER).into_iter().chain(self.p.files().map(String::from));
        let own: std::collections::BTreeSet<String> = own.collect();
        let made = own.iter().filter_map(|file| {
            let name = file.strip_prefix(FOLDER)?.strip_prefix('/')?.strip_suffix(".luau")?;
            declared(name, Owner::Game, file, &self.p.now(file)?).ok()
        });
        let foreign = |c: &&Component| matches!(c.from, Owner::Package(_));
        let mut all = Components::engine();
        self.p.components.iter().filter(foreign).cloned().chain(made).for_each(|c| drop(all.add(c)));
        all
    }
}
