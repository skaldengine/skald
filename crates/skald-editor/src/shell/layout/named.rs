use super::{
    Place,
    plan::{self, DEFAULT},
};
use crate::{
    panel,
    shell::dock::{self, Pane},
};
use anyhow::{Context, Result, bail};
use egui_tiles::Tree;
use serde::{Deserialize, Serialize};
use skald_core::files::Workspace;
use std::path::{Path, PathBuf};

#[derive(Serialize, Deserialize)]
pub struct Stored {
    #[serde(default)]
    pub place: Place,
    pub tree: Tree<Pane>,
}
#[derive(Serialize)]
pub struct Ref<'a> {
    pub place: &'a Place,
    pub tree: &'a Tree<Pane>,
}
#[derive(Serialize, Deserialize)]
struct File<W> {
    title: String,
    windows: Vec<W>,
}

#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum Owner {
    Editor,
    Game,
    Mine,
}
impl Owner {
    fn prefix(self) -> &'static str {
        match self {
            Self::Editor => "",
            Self::Game => "game:",
            Self::Mine => "mine:",
        }
    }
}
#[derive(Clone, PartialEq, Debug)]
pub struct Entry {
    pub id: String,
    pub title: String,
    pub owner: Owner,
}

pub struct Shelf {
    mine: PathBuf,
    game: PathBuf,
}
impl Shelf {
    pub fn new(root: &Workspace, game: &str) -> Self {
        let mine = skald_files::personal::notes().join("layouts");
        Self { mine, game: root.game(game).join("editor/layouts") }
    }
    fn folder(&self, owner: Owner) -> &Path {
        if owner == Owner::Mine { &self.mine } else { &self.game }
    }
    pub fn list(&self) -> Vec<Entry> {
        let built_in = |b: &plan::BuiltIn| Entry { id: b.id.into(), title: b.title.into(), owner: Owner::Editor };
        let mut all: Vec<Entry> = plan::ALL.iter().map(built_in).collect();
        for owner in [Owner::Game, Owner::Mine] {
            let files = std::fs::read_dir(self.folder(owner)).into_iter().flatten().flatten().map(|f| f.path());
            let mut names: Vec<String> = files
                .filter(|f| f.extension().is_some_and(|e| e == "json"))
                .filter_map(|f| f.file_stem()?.to_str().map(str::to_string))
                .collect();
            names.sort();
            let entry = |n: String| Entry { id: format!("{}{n}", owner.prefix()), title: n.replace('_', " "), owner };
            all.extend(names.into_iter().map(entry));
        }
        all
    }
    pub fn load(&self, id: &str) -> Result<Vec<Stored>> {
        if let Some(b) = plan::find(id) {
            return Ok(vec![Stored { place: Place::default(), tree: plan::tree(&b.plan, "main") }]);
        }
        let owner = [Owner::Game, Owner::Mine].into_iter().find(|o| id.starts_with(o.prefix()));
        let owner = owner.with_context(|| format!("there is no layout '{id}'"))?;
        let file = self.path(owner, &id[owner.prefix().len()..])?;
        let text = std::fs::read(&file).with_context(|| format!("there is no layout '{id}'"))?;
        let read: File<Stored> =
            serde_json::from_slice(&text).with_context(|| format!("{} is no layout", file.display()))?;
        let windows: Vec<Stored> = read.windows.into_iter().filter_map(tidy).collect();
        if windows.is_empty() {
            bail!("the layout '{}' has no window that this editor knows", read.title);
        }
        Ok(windows)
    }
    pub fn save(&self, owner: Owner, title: &str, windows: Vec<Ref>) -> Result<String> {
        let name = title.trim().to_lowercase().replace(' ', "_");
        let file = self.path(owner, &name)?;
        crate::files::write_json(&file, &File { title: title.trim().into(), windows })?;
        Ok(format!("{}{name}", owner.prefix()))
    }
    pub fn delete(&self, id: &str) -> Result<()> {
        let name = id.strip_prefix(Owner::Mine.prefix()).with_context(|| format!("'{id}' is not one of yours"))?;
        std::fs::remove_file(self.path(Owner::Mine, name)?).with_context(|| format!("'{name}' could not be deleted"))
    }
    fn path(&self, owner: Owner, name: &str) -> Result<PathBuf> {
        let good = !name.is_empty() && name.chars().all(|c| c.is_alphanumeric() || "_-".contains(c));
        if !good {
            bail!("'{name}' is no name for a file, use letters, digits, spaces, _ and -");
        }
        Ok(self.folder(owner).join(format!("{name}.json")))
    }
}
pub fn tidy(mut s: Stored) -> Option<Stored> {
    for id in super::ids(&s.tree) {
        if panel::find(&id).is_none() {
            dock::take(&mut s.tree, &id);
        }
    }
    dock::place::flatten(&mut s.tree, None);
    (!super::ids(&s.tree).is_empty()).then_some(s)
}
pub fn title(id: &str) -> String {
    let name = id.split_once(':').map_or(id, |(_, n)| n);
    plan::find(id).map_or_else(|| name.replace('_', " "), |b| b.title.into())
}
pub fn usual() -> Vec<Stored> {
    let plan = &plan::find(DEFAULT).unwrap_or(&plan::ALL[0]).plan;
    vec![Stored { place: Place::default(), tree: plan::tree(plan, "main") }]
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::shell::layout::{ids, lone};
    fn shelf(name: &str) -> (Shelf, PathBuf) {
        let dir = std::env::temp_dir().join(format!("skald_layouts_{name}_{}", std::process::id()));
        let _ = std::fs::remove_dir_all(&dir);
        (Shelf { mine: dir.join("mine"), game: dir.join("game") }, dir)
    }
    fn sorted(t: &Tree<Pane>) -> Vec<String> {
        let mut all = ids(t);
        all.sort();
        all
    }
    #[test]
    fn a_layout_goes_into_a_file_and_back() {
        let (s, dir) = shelf("back");
        let (tree, place) = (plan::tree(&plan::ALL[1].plan, "main"), Place::default());
        let more = lone("window", Pane::new("console"));
        for owner in [Owner::Game, Owner::Mine] {
            let windows = vec![Ref { place: &place, tree: &tree }, Ref { place: &place, tree: &more }];
            let id = s.save(owner, "Two screens", windows).unwrap();
            let back = s.load(&id).unwrap();
            assert_eq!(back.len(), 2);
            assert_eq!(sorted(&back[0].tree), sorted(&tree));
        }
        let titles: Vec<String> = s.list().into_iter().skip(3).map(|e| e.title).collect();
        assert_eq!(titles, ["two screens", "two screens"]);
        s.delete("mine:two_screens").unwrap();
        assert_eq!(s.list().len(), 4);
        assert!(s.delete("game:two_screens").is_err() && s.delete("default").is_err());
        let _ = std::fs::remove_dir_all(dir);
    }
    #[test]
    fn windows_that_no_longer_exist_are_left_out() {
        let (s, dir) = shelf("old");
        let place = Place::default();
        let (known, gone) = (lone("a", Pane::new("console")), lone("b", Pane::new("dinosaur")));
        let id =
            s.save(Owner::Mine, "old", vec![Ref { place: &place, tree: &known }, Ref { place: &place, tree: &gone }]);
        assert_eq!(s.load(&id.unwrap()).unwrap().len(), 1);
        let id = s.save(Owner::Mine, "older", vec![Ref { place: &place, tree: &gone }]).unwrap();
        assert!(s.load(&id).is_err_and(|e| format!("{e:#}").contains("no window")));
        assert!(s.save(Owner::Mine, "../x", vec![]).is_err() && s.load("mine:../x").is_err());
        let _ = std::fs::remove_dir_all(dir);
    }
}
