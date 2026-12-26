mod block;
mod index;
mod join;
mod names;
mod turn;
mod ways;

pub use index::Index;
use index::Space;
pub use ways::{MOVES, part_name, zero};

use crate::text::Page;
use anyhow::Result;
use std::collections::BTreeMap;

pub type Pages = BTreeMap<String, Page>;

pub fn groups<'a>(files: impl Iterator<Item = &'a String>) -> BTreeMap<String, Vec<String>> {
    let mut all: BTreeMap<String, Vec<String>> = BTreeMap::new();
    for file in files {
        let Some(path) = file.strip_suffix(".toml") else { continue };
        let scene = path.strip_prefix("scenes/").map(|p| p.split('/').next().unwrap_or(p));
        let space = scene.map(|s| format!("scenes/{s}")).or(path.starts_with("prefabs/").then(|| path.into()));
        if let Some(space) = space {
            all.entry(space).or_default().push(file.clone());
        }
    }
    for (space, files) in &mut all {
        files.sort_by_key(|f| (*f != format!("{space}.toml"), f.clone()));
    }
    all
}

pub fn convert(pages: &mut Pages, used: &[String]) -> Result<(Vec<(String, String)>, Index)> {
    let groups = groups(pages.keys());
    let mut index = Index::default();
    for (name, files) in &groups {
        let space = Space::read(&files.iter().map(|f| &pages[f]).collect::<Vec<_>>());
        match name.strip_prefix("prefabs/") {
            Some(prefab) => index.prefabs.insert(prefab.into(), space),
            None => index.scenes.insert(name.clone(), space),
        };
    }
    let inside = pages.iter().filter(|(f, _)| f.starts_with("prefabs/"));
    let many: Vec<String> = inside.flat_map(|(_, page)| join::words(page)).chain(used.iter().cloned()).collect();
    let mut vehicles = vec![];
    for (name, files) in &groups {
        let space = name.strip_prefix("prefabs/").map_or_else(|| &index.scenes[name], |p| &index.prefabs[p]);
        let mut own: Vec<Page> = files.iter().filter_map(|f| pages.remove(f)).collect();
        for (nr, page) in own.iter_mut().enumerate() {
            names::names(page, &index, space, nr)?;
            turn::turn(page, &index)?;
        }
        vehicles.extend(join::join_up(&mut own, &many)?);
        pages.extend(files.iter().cloned().zip(own));
    }
    Ok((vehicles, index))
}
