//! Fremde Dateien lesen: Modelle, Figuren, Bewegungen und Bilder aus anderen Programmen.
//!
//! Alles kommt als [`gltf::Doc`] heraus, gleich woher es stammt. Was daraus im Spiel wird, entscheidet `skald import`.
//! Das fertige Spiel braucht nichts hiervon, deshalb hängt nur das Werkzeug an diesem Crate.
//!
//! Den Dateien ist nicht zu trauen. Jede Länge und jeder Verweis wird geprüft, bevor er gilt, und ein Fehler ist ein
//! Satz, der sagt, was nicht stimmt.
mod fbx;
pub mod gltf;
pub mod picture;

use anyhow::{Result, bail};
use std::path::Path;

/// Endungen der Modelle, die [`open`] liest. Kommt ein Ding in mehreren davon, ist die erste die beste
pub const MODELS: [&str; 5] = ["glb", "gltf", "vrm", "fbx", "obj"];
/// Endungen von Dateien, in denen nur Bewegungen stehen. `.vrma` ist ein glTF, `.bvh` liest `skald import` selbst
pub const MOTIONS: [&str; 2] = ["bvh", "vrma"];

/// Ein Modell öffnen, gleich in welchem Format
pub fn open(path: &Path) -> Result<gltf::Doc> {
    let end = path.extension().map(|e| e.to_string_lossy().to_lowercase()).unwrap_or_default();
    match end.as_str() {
        "glb" | "gltf" | "vrm" | "vrma" => gltf::Doc::open(path),
        "fbx" => fbx::open(path),
        "obj" => fbx::obj::open(path),
        "" => bail!("{} is not a file with an ending. Models end in {}", path.display(), endings()),
        e => bail!(
            "{}: .{e} files cannot be read. Export the model as .glb from the program it was made in. \
             Skald reads {}",
            path.display(),
            endings()
        ),
    }
}
/// Alle Endungen in einem Satz
pub fn endings() -> String {
    MODELS.map(|e| format!(".{e}")).join(", ")
}
