use super::declared;
use crate::{
    files,
    scene::object::{Component, Components, Owner},
    script::component::BUILT,
};
use skald_packages::Packages;
use std::{
    collections::HashMap,
    path::PathBuf,
    sync::{LazyLock, Mutex, PoisonError},
};

type Made = Result<Component, String>;
static KNOWN: LazyLock<Mutex<HashMap<String, (String, Made)>>> = LazyLock::new(Default::default);

fn once(name: &str, from: &Owner, file: &str, text: &str) -> Made {
    let lock = || KNOWN.lock().unwrap_or_else(PoisonError::into_inner);
    if let Some((_, made)) = lock().get(file).filter(|(old, _)| old == text) {
        return made.clone();
    }
    let made = declared(name, from.clone(), file, text);
    lock().insert(file.into(), (text.into(), made.clone()));
    made
}

pub struct Found {
    pub all: Components,
    pub failed: Vec<String>,
}

pub fn gather(packs: &Packages) -> Found {
    let mut found = Found { all: Components::engine(), failed: vec![] };
    for (name, text) in BUILT {
        let made = once(name, &Owner::Engine, &format!("skald/components/{name}.luau"), text);
        found.take(made);
    }
    for p in packs.list.iter() {
        let place = format!("packages/{}/components", p.info.name);
        found.read(p.dir.join("components"), &Owner::Package(p.info.name.clone()), &place);
    }
    found.read(packs.game.join("scripts/components"), &Owner::Game, "scripts/components");
    found
}
impl Found {
    fn read(&mut self, dir: PathBuf, from: &Owner, place: &str) {
        let mut all = files::list(dir);
        all.sort();
        for path in all.iter().filter(|p| p.extension().is_some_and(|x| x == "luau")) {
            let name = path.file_stem().unwrap_or_default().to_string_lossy();
            let file = format!("{place}/{name}.luau");
            let text = files::read_to_string(path).map_err(|e| format!("{file}: {e}"));
            self.take(text.and_then(|t| once(&name, from, &file, &t)));
        }
    }
    fn take(&mut self, made: Made) {
        if let Err(e) = made.and_then(|c| self.all.add(c)) {
            self.failed.push(e);
        }
    }
}
