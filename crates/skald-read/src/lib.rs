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
mod usd;

use anyhow::{Context, Result, bail, ensure};
use std::path::Path;

/// Endungen der Modelle, die [`open`] liest. Kommt ein Ding in mehreren davon, ist die erste die beste
pub const MODELS: [&str; 9] = ["glb", "gltf", "vrm", "fbx", "usdz", "usd", "usdc", "usda", "obj"];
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
    let empty = std::fs::metadata(path).is_ok_and(|m| m.is_file() && m.len() == 0);
    ensure!(!empty, "{} is empty. Export or download it again", path.display());
    match ending(path).as_str() {
        "glb" | "gltf" | "vrm" | "vrma" => gltf::Doc::open(path),
        "fbx" => fbx::open(path),
        "obj" => fbx::obj::open(path),
        "usdz" | "usd" | "usdc" | "usda" => usd::open(path),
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
pub fn load(p: &Path) -> Result<Vec<u8>> {
    let m = std::fs::metadata(p).with_context(|| format!("{} is missing", p.display()))?;
    ensure!(m.is_file(), "{} is not a file", p.display());
    ensure!(m.len() <= LARGEST, "{} has more than 4 GB. Split it", p.display());
    let b = std::fs::read(p).with_context(|| format!("could not read {}", p.display()))?;
    // Aus einem Repo ohne Git LFS kommt statt der Datei nur ein Zettel, auf dem ihre Prüfsumme steht
    let note = b.starts_with(b"version https://git-lfs");
    ensure!(!note, "{} is only a placeholder. Fetch the file itself with: git lfs pull", p.display());
    Ok(b)
}
/// Alle Endungen in einem Satz
pub fn endings() -> String {
    MODELS.map(|e| format!(".{e}")).join(", ")
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn a_file_with_nothing_in_it_says_so() {
        let dir = std::env::temp_dir().join(format!("skald_nothing_{}", std::process::id()));
        std::fs::create_dir_all(&dir).unwrap();
        let note = "version https://git-lfs.github.com/spec/v1\noid sha256:00\nsize 7\n";
        for (file, text, want) in
            [("a b.glb", "", "is empty"), ("ü.fbx", note, "git lfs pull"), ("c.obj", "", "is empty")]
        {
            std::fs::write(dir.join(file), text).unwrap();
            let e = format!("{:#}", open(&dir.join(file)).err().unwrap());
            assert!(e.contains(want) && e.contains(file), "{e}");
        }
        let e = open(&dir.join("no.glb")).err().unwrap();
        assert!(format!("{e:#}").contains("is missing"), "{e:#}");
        std::fs::remove_dir_all(dir).unwrap();
    }
}
