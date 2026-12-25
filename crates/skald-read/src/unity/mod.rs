mod file;
mod ids;
mod look;
mod mesh;
mod nodes;
mod parts;
#[cfg(test)]
mod tests;
mod things;
mod world;
mod yaml;

use crate::{gltf::Doc, project::Stage};
use anyhow::{Context, Result, bail};
use parts::Known;
use std::{
    collections::HashMap,
    path::{Path, PathBuf},
    rc::Rc,
};
use yaml::Thing;

struct Project {
    stage: Stage,
    guids: HashMap<String, PathBuf>,
    files: HashMap<PathBuf, Option<Rc<Vec<Thing>>>>,
    models: HashMap<PathBuf, Option<Rc<Known>>>,
    looks: HashMap<PathBuf, Option<usize>>,
    count: usize,
    bodies: Vec<usize>,
}
pub fn open(path: &Path) -> Result<Doc> {
    let path = std::path::absolute(path)?;
    let first = file::read(&path).with_context(|| path.display().to_string())?;
    let mut p = Project {
        stage: Stage::new(),
        guids: file::guids(&file::roots(&path)),
        files: HashMap::from([(path.clone(), Some(Rc::new(first)))]),
        models: HashMap::new(),
        looks: HashMap::new(),
        count: 0,
        bodies: vec![],
    };
    let world = p.load(&path, 0)?.with_context(|| format!("{} is empty", path.display()))?;
    let name = path.file_stem().unwrap_or_default().to_string_lossy();
    let top = p.build(&world, &name);
    p.stage.cover(&p.bodies);
    let d = &p.stage.doc;
    if d.list("nodes").iter().all(|n| n["mesh"].is_null()) && d.j["extensions"].is_null() {
        bail!("nothing in {} can be taken along. {}", path.display(), p.stage.missing().join(". "));
    }
    p.stage.done(&name, top)
}
