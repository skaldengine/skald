//! Modelle, Oberflächen und Klänge der Laborszene `modi`, siehe art/labor/modi/README.md:
//!   cargo run --release -p skald-start --example labor -- games/labor
//! Alles heißt dort `modi_…`, auch die Stoffe in den Modellen.
use anyhow::{Context, Result};
use skald_asset::RawMesh;
use skald_start::{models, sounds, textures};
use std::path::Path;

const MODELS: [&str; 16] = [
    "island_m",
    "island_l",
    "mushroom",
    "flag",
    "slab",
    "plate",
    "plate_rim",
    "spikes",
    "spike_base",
    "coin",
    "meadow0",
    "meadow1",
    "tree0",
    "tree1",
    "rock0",
    "wanderer",
];
const TEXTURES: [&str; 11] =
    ["grass", "earth", "rock", "stone", "moss", "wood", "cloth", "steel", "paint", "metal", "concrete"];
const SOUNDS: [&str; 6] = ["spring", "click", "door", "coin", "point", "win"];

/// Dateien aus `from` mit neuem Namen nach `to`. Eine vorhandene Datei wird ersetzt, nicht beschrieben
fn rename(from: &Path, to: &Path) -> Result<()> {
    std::fs::create_dir_all(to)?;
    for f in std::fs::read_dir(from)?.flatten() {
        let new = to.join(format!("modi_{}", f.file_name().to_string_lossy()));
        std::fs::remove_file(&new).ok();
        std::fs::rename(f.path(), new)?;
    }
    Ok(())
}
fn main() -> Result<()> {
    let to = std::env::args().nth(1).context("labor <folder of the game>")?;
    let (to, tmp) = (Path::new(&to), Path::new("cache/modi_new"));
    models::write(&tmp.join("models"), &MODELS)?;
    for f in std::fs::read_dir(tmp.join("models"))?.flatten() {
        let mut m = RawMesh::load(&f.path())?;
        m.materials.iter_mut().for_each(|n| *n = format!("modi_{n}"));
        m.save(&f.path())?;
    }
    textures::write(&tmp.join("textures"), &TEXTURES)?;
    sounds::write(&tmp.join("sounds"), &SOUNDS)?;
    for d in ["models", "textures", "sounds"] {
        rename(&tmp.join(d), &to.join(d))?;
    }
    std::fs::remove_dir_all(tmp)?;
    Ok(())
}
