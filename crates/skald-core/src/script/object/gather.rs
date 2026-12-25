use super::declared;
use crate::{
    files,
    scene::object::{Components, Owner},
};
use skald_packages::Packages;
use std::path::PathBuf;

pub struct Found {
    pub all: Components,
    pub failed: Vec<String>,
}

pub fn gather(packs: &Packages) -> Found {
    let mut found = Found { all: Components::engine(), failed: vec![] };
    for p in packs.list.iter() {
        let place = format!("packages/{}/components", p.info.name);
        found.read(p.list("components"), &Owner::Package(p.info.name.clone()), &place);
    }
    found.read(files::list(packs.game.join("scripts/components")), &Owner::Game, "scripts/components");
    found
}
impl Found {
    fn read(&mut self, mut all: Vec<PathBuf>, from: &Owner, place: &str) {
        all.sort();
        for path in all.iter().filter(|p| p.extension().is_some_and(|x| x == "luau")) {
            let name = path.file_stem().unwrap_or_default().to_string_lossy();
            let file = format!("{place}/{name}.luau");
            let text = files::read_to_string(path).map_err(|e| format!("{file}: {e}"));
            let made = text.and_then(|t| declared(&name, from.clone(), &file, &t));
            if let Err(e) = made.and_then(|c| self.all.add(c)) {
                self.failed.push(e);
            }
        }
    }
}
