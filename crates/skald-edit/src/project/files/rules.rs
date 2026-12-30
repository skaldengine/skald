use super::{
    super::{Named, Project},
    Shelf, below, last, parent,
};
use anyhow::{Result, bail, ensure};
use skald_core::files::{check_name, within};

const FIXED: [&str; 22] = [
    "game.toml",
    "materials.toml",
    "ui.toml",
    "input.toml",
    "settings.toml",
    "items.toml",
    "skills.toml",
    "people.toml",
    "facts.toml",
    "net.toml",
    "sound.toml",
    "impacts.toml",
    "buffs.toml",
    "budget.toml",
    "pictures.toml",
    "playtest.toml",
    "calm.toml",
    "imports.toml",
    "assets.toml",
    "package.toml",
    "packages.toml",
    "packages.lock",
];
const FOREIGN: [&str; 4] = ["art", "cache", "dist", "packages"];
const RESERVED: [&str; 6] = ["con", "prn", "aux", "nul", "com1", "lpt1"];

impl Project {
    pub(super) fn is_there(&self, path: &str) -> bool {
        match self.files.get(path) {
            Some(f) => !f.is_gone(),
            None => within(&self.game, path).is_ok_and(|p| p.exists()),
        }
    }
    pub(super) fn is_folder(&self, path: &str) -> bool {
        within(&self.game, path).is_ok_and(|p| p.is_dir())
    }
    pub(super) fn may_leave(&self, path: &str) -> Result<()> {
        ensure!(self.brought(path).is_none(), "{path} belongs to a package, so it can only be read here");
        ensure!(self.is_there(path), "There is no {path} in this game");
        let top = path.split('/').next().unwrap_or_default();
        ensure!(!FOREIGN.contains(&top) && !top.starts_with('.'), "{path} does not belong to the files of the game");
        ensure!(path != "game.toml", "game.toml is what makes this folder a game, it has to stay");
        if let Some((Named::Script, name)) = Named::of_file(path) {
            self.may_move(Named::Script, name)?;
        }
        if let Some(scene) = below(path, "scenes").filter(|s| !s.contains('/') && self.is_folder(path)) {
            let main = self.is_there(&format!("{path}.toml"));
            ensure!(!main, "This folder holds parts of the scene {scene} and goes where the scene goes");
        }
        Ok(())
    }
    pub(super) fn may_go(&self, from: &str, to: &str) -> Result<()> {
        self.may_leave(from)?;
        self.may_fit(from, to)
    }
    pub(super) fn may_fit(&self, from: &str, to: &str) -> Result<()> {
        ensure!(from != to, "{from} is there already");
        ensure!(below(to, from).is_none(), "A folder cannot go into itself");
        ensure!(!FIXED.contains(&from), "The engine looks for {from} under this name");
        self.may_be(to)?;
        let folder = self.is_folder(from);
        let shelf = match folder {
            true => from.split('/').next().and_then(Shelf::named),
            false => Shelf::of(from).filter(|s| s.split(from, |f| self.is_there(f)).is_some()),
        };
        let Some(shelf) = shelf else { return self.has_room(from, to) };
        let (dir, title) = (shelf.dir, shelf.title);
        ensure!(from != dir, "The engine looks for each {title} in the folder {dir}/, it has to keep its name");
        let Some(rest) = below(to, dir) else {
            bail!("A {title} has to stay in the folder {dir}/, only there the engine finds it")
        };
        ensure!(
            shelf.named != Some(Named::Scene) || !rest.contains('/') || folder,
            "A scene cannot be moved into a folder here yet. Move {from} and its script yourself and write the new \
             name, such as 'regions/north', wherever the scene is named"
        );
        ensure!(
            shelf.nested || !rest.contains('/') || folder,
            "The engine looks for each {title} directly in {dir}/, not in folders inside of it"
        );
        if !folder {
            let end = shelf.split(from, |f| self.is_there(f)).map_or("", |s| s.1);
            let Some(name) = rest.strip_suffix(end).filter(|n| !n.is_empty()) else {
                bail!("{} has to end with {end}, otherwise the engine does not find it", last(to))
            };
            match shelf.named {
                Some(what) => what.check(name)?,
                None => ensure!(
                    name.split('/').all(|p| !p.is_empty() && p.chars().all(plain)),
                    "The name of a {title} has only letters, digits, _ and -"
                ),
            }
            let there = |e: &&&str| self.is_there(&format!("{dir}/{name}{e}"));
            let other = shelf.ends.iter().find(there).map(|e| format!("{dir}/{name}{e}"));
            let other = other.filter(|o| !shelf.with_end && !same_but_case(from, to) && o != from);
            ensure!(other.is_none(), "There is already a {title} called {name}");
        }
        self.has_room(from, to)
    }
    pub(super) fn may_be(&self, path: &str) -> Result<()> {
        check_name(path)?;
        ensure!(!path.is_empty(), "The name is empty");
        for part in path.split('/') {
            let odd = part.chars().any(|c| c.is_control() || "<>:\"|?*\\".contains(c));
            let ends = part.ends_with(['.', ' ']) || part.starts_with([' ', '.']);
            let stem = part.split('.').next().unwrap_or_default().to_ascii_lowercase();
            ensure!(
                !part.is_empty() && !odd && !ends && !RESERVED.contains(&stem.as_str()),
                "'{part}' cannot be the name of a file on every computer"
            );
        }
        let top = path.split('/').next().unwrap_or_default();
        ensure!(!FOREIGN.contains(&top), "The folder {top}/ does not belong to the files of the game");
        Ok(())
    }
    pub(super) fn has_room(&self, from: &str, to: &str) -> Result<()> {
        let (dir, name) = (parent(to), last(to));
        let all = std::fs::read_dir(self.game.join(dir)).into_iter().flatten().flatten();
        for e in all {
            let there = e.file_name().to_string_lossy().into_owned();
            let path = if dir.is_empty() { there.clone() } else { format!("{dir}/{there}") };
            ensure!(!there.eq_ignore_ascii_case(name) || path == from, "{path} is there already");
        }
        Ok(())
    }
}
fn plain(c: char) -> bool {
    c.is_ascii_alphanumeric() || c == '_' || c == '-'
}
fn same_but_case(a: &str, b: &str) -> bool {
    a.eq_ignore_ascii_case(b)
}
