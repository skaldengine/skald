//! Szenen aus einem Projekt von Godot (`.tscn`), mit allem, worauf sie zeigen: andere Szenen, Modelle, Materialien,
//! Bilder, Lampen, Kameras und Körper. Das Format ist Text und steht in der Anleitung von Godot unter „TSCN file
//! format“. Skripte kommen nicht mit, dafür steht am Ende, was fehlt.
mod file;
mod look;
mod mesh;
mod nodes;
#[cfg(test)]
mod tests;
mod text;
mod things;

use crate::{gltf::Doc, project::Stage};
use anyhow::{Context, Result, bail, ensure};
use file::File;
use mesh::Body;
use std::{
    collections::HashMap,
    path::{Path, PathBuf},
    rc::Rc,
};
use text::Part;

struct Project {
    /// Ordner mit `project.godot`. Alle Wege beginnen dort
    root: PathBuf,
    stage: Stage,
    files: HashMap<PathBuf, Option<Rc<File>>>,
    looks: HashMap<(PathBuf, usize), Option<usize>>,
    meshes: HashMap<(PathBuf, usize), Option<Body>>,
    /// Knoten → seine Art in Godot
    kinds: HashMap<usize, String>,
    /// Lampe oder Kamera → alle ihre Angaben, auch die aus einer Szene weiter innen
    values: HashMap<usize, Part>,
    /// Knoten, an denen Körper zum Dagegenstoßen hängen
    bodies: Vec<usize>,
}
pub fn open(path: &Path) -> Result<Doc> {
    let path = std::path::absolute(path)?;
    let above = path.parent().unwrap_or(Path::new("."));
    let root = above.ancestors().find(|d| d.join("project.godot").is_file()).unwrap_or(above).to_path_buf();
    let first = File::read(&path, &root)?;
    ensure!(first.parts.iter().any(|p| p.tag == "node"), "{} is no scene of Godot", path.display());
    let mut p = Project {
        root,
        stage: Stage::new(),
        files: HashMap::from([(path.clone(), Some(Rc::new(first)))]),
        looks: HashMap::new(),
        meshes: HashMap::new(),
        kinds: HashMap::new(),
        values: HashMap::new(),
        bodies: vec![],
    };
    let top = p.scene(&path, 0)?.with_context(|| format!("{} has no nodes", path.display()))?;
    p.stage.cover(&p.bodies);
    let (d, name) = (&p.stage.doc, path.file_stem().unwrap_or_default().to_string_lossy());
    if d.list("nodes").iter().all(|n| n["mesh"].is_null()) && d.j["extensions"].is_null() {
        bail!("nothing in {} can be taken along. {}", path.display(), p.stage.missing().join(". "));
    }
    p.stage.done(&name, top.node)
}
