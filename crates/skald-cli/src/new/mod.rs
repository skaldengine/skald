//! `skald new`: kleines, sofort spielbares Startspiel. Alle Modelle und Oberflächen entstehen hier aus Rechenregeln,
//! danach liegen sie als ganz normale Dateien im Spiel und dürfen ersetzt werden.
mod models;
mod terrain;
mod textures;

use crate::names::name_ok;
use anyhow::{Result, ensure};
use skald_asset::make::save_height;
use std::path::Path;

/// Textdateien des Startspiels. `NAME` wird durch den Namen ersetzt.
const FILES: [(&str, &str); 9] = [
    ("materials.toml", include_str!("../../template/materials.toml")),
    ("scenes/start.toml", include_str!("../../template/start.toml")),
    ("scripts/start.luau", include_str!("../../template/start.luau")),
    ("characters/wanderer.toml", include_str!("../../template/character.toml")),
    ("anims/wanderer.toml", include_str!("../../template/anims.toml")),
    ("bots/walk.luau", include_str!("../../template/walk.luau")),
    ("bots/climb.luau", include_str!("../../template/climb.luau")),
    ("pictures.toml", include_str!("../../template/pictures.toml")),
    ("game.toml", include_str!("../../template/game.toml")),
];

pub fn create(root: &Path, name: &str) -> Result<()> {
    ensure!(name_ok(name), "'{name}' cannot be used as a name. Allowed: letters a–z, digits, _ and -");
    let dir = root.join("games").join(name);
    ensure!(!dir.exists(), "{} already exists, nothing was overwritten", dir.display());
    println!("Creating {} …", dir.display());
    let r = fill(&dir, name);
    if r.is_err() {
        // Halbe Spiele nicht liegen lassen, der Ordner ist von eben
        std::fs::remove_dir_all(&dir).ok();
    }
    r?;
    println!(
        "Done. Next steps:\n\
         \x20 skald --game {name} play     play it\n\
         \x20 skald --game {name} dev      open it, every saved file appears at once\n\
         \x20 skald --game {name} check    check everything without a graphics card\n\
         \x20 games/{name}/scenes/start.toml and scripts/start.luau are the best places to start"
    );
    Ok(())
}
fn fill(dir: &Path, name: &str) -> Result<()> {
    let mut title = name.replace(['_', '-'], " ");
    title[..1].make_ascii_uppercase();
    let tex = dir.join("textures");
    let (a, b) = rayon::join(|| textures::write(&tex), || models::write(&dir.join("models")));
    a?;
    b?;
    save_height(&dir.join("terrain.hgt"), 481, -120.0, 0.5, terrain::height)?;
    for (f, t) in FILES {
        let p = dir.join(f);
        std::fs::create_dir_all(p.parent().unwrap())?;
        std::fs::write(p, t.replace("\r\n", "\n").replace("TITLE", &title).replace("NAME", name))?;
    }
    Ok(())
}
