//! `skald import`: glTF-Dateien werden zu Modell, Textursätzen und Materialien im Ordner eines Spiels.
//! glTF schaut nach +z und zählt grüne Normalen nach oben, Skald nach −z und nach unten. Beides dreht sich hier um.
mod convert;
mod corners;
mod fields;
mod human;
mod limbs;
mod material;
mod morphs;
mod naming;
mod part;
mod pose;
mod single;
mod skeleton;
mod split;
mod store;
mod tangents;
#[cfg(test)]
mod tests;
mod textures;
mod tones;

use crate::names::{name_ok, slug};
use anyhow::{Context, Result, ensure};
use skald_asset::gltf::Doc;
use std::path::{Path, PathBuf};

#[derive(clap::Args)]
pub struct Opts {
    /// File, .glb or .gltf
    file: PathBuf,
    /// Name in the game, default is the file name
    #[arg(long)]
    name: Option<String>,
    /// Scale factor, for example 0.01 if the file was made in centimetres
    #[arg(long, default_value_t = 1.0)]
    scale: f32,
    /// Turn around the vertical axis, in degrees. Default 180: forward is +z in glTF and −z in Skald
    #[arg(long, allow_hyphen_values = true)]
    turn: Option<f32>,
    /// Leave out the skeleton, the model keeps the pose from the file
    #[arg(long = "static")]
    rigid: bool,
    /// Vertex colours are already Skald masks (occlusion, snow, variation, second layer), not a colour
    #[arg(long)]
    masks: bool,
    /// One model per object in the file, each standing at its own origin. For sets of rocks or plants
    #[arg(long)]
    split: bool,
}
/// Ein Auftrag: welche Datei, unter welchem Namen, in welches Spiel
struct Job<'a> {
    game: &'a str,
    /// Ordner des Spiels
    dir: PathBuf,
    name: String,
    doc: Doc,
    o: &'a Opts,
}

pub fn run(root: &Path, game: &str, o: &Opts) -> Result<()> {
    let dir = root.join("games").join(game);
    ensure!(dir.join("game.toml").exists(), "Game '{game}' does not exist. Create it with: skald new {game}");
    ensure!(o.scale > 0.0 && o.scale.is_finite(), "--scale must be greater than 0");
    let name = o.name.clone().unwrap_or_else(|| slug(&o.file.file_stem().unwrap_or_default().to_string_lossy()));
    ensure!(name_ok(&name), "'{name}' cannot be used as a name. Choose one with --name (a–z, digits, _ and -)");
    let list = dir.join("materials.toml");
    store::materials(&list).with_context(|| format!("{} has an error, fix that first", list.display()))?;
    let j = Job { game, dir, name, doc: Doc::open(&o.file)?, o };
    if o.split { split::run(&j) } else { single::run(&j) }
}
