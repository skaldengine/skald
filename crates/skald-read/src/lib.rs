//! Fremde Dateien lesen: Modelle, Figuren, Bewegungen und Bilder aus anderen Programmen.
//!
//! Alles kommt als [`gltf::Doc`] heraus, gleich woher es stammt. Was daraus im Spiel wird, entscheidet `skald import`.
//! Das fertige Spiel braucht nichts hiervon, deshalb hängt nur das Werkzeug an diesem Crate.
//!
//! Den Dateien ist nicht zu trauen. Jede Länge und jeder Verweis wird geprüft, bevor er gilt, und ein Fehler ist ein
//! Satz, der sagt, was nicht stimmt.
mod fbx;
pub mod gltf;
mod godot;
pub mod picture;
mod project;
mod unity;

use anyhow::{Context, Result, bail, ensure};
use std::path::Path;

/// Endungen der Modelle, die [`open`] liest. Kommt ein Ding in mehreren davon, ist die erste die beste
pub const MODELS: [&str; 5] = ["glb", "gltf", "vrm", "fbx", "obj"];
/// Endungen von Dateien, in denen nur Bewegungen stehen. `.vrma` ist ein glTF, `.bvh` liest `skald import` selbst
pub const MOTIONS: [&str; 2] = ["bvh", "vrma"];

/// Endungen der Szenen anderer Engines, die [`open`] liest
pub const SCENES: [&str; 3] = ["tscn", "unity", "prefab"];

/// Ein Modell oder eine Szene öffnen, gleich in welchem Format
pub fn open(path: &Path) -> Result<gltf::Doc> {
    match ending(path).as_str() {
        "tscn" => godot::open(path),
        "unity" | "prefab" => unity::open(path),
        _ => open_model(path),
    }
}
fn ending(path: &Path) -> String {
    path.extension().map(|e| e.to_string_lossy().to_lowercase()).unwrap_or_default()
}
/// Nur Modelle. Aus ihnen besteht eine Szene, und so kann keine Szene sich selbst enthalten
fn open_model(path: &Path) -> Result<gltf::Doc> {
    match ending(path).as_str() {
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
/// Größer ist keine Datei, die der Import liest
const LARGEST: u64 = 4 << 30;

/// Eine ganze Datei. Nur gewöhnliche: Ein Gerät oder eine Leitung gäbe womöglich nie etwas zurück
fn load(p: &Path) -> Result<Vec<u8>> {
    let m = std::fs::metadata(p).with_context(|| format!("{} is missing", p.display()))?;
    ensure!(m.is_file(), "{} is not a file", p.display());
    ensure!(m.len() <= LARGEST, "{} has more than 4 GB. Split it", p.display());
    std::fs::read(p).with_context(|| format!("could not read {}", p.display()))
}
/// Alle Endungen in einem Satz
pub fn endings() -> String {
    MODELS.map(|e| format!(".{e}")).join(", ")
}
