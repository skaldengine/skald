//! Alle Beispiele einmal aufnehmen und messen. Braucht die Grafikkarte für sich allein.
use super::{BASE, Cost, GAME, names};
use crate::{
    engine::{Engine, Eye, measure as timing},
    tools::compare::{Picture, Pictures},
};
use anyhow::Result;
use std::path::Path;

/// `only`: nur dieses Beispiel
pub fn measure(root: &Path, only: Option<&str>) -> Result<()> {
    let mut e = Engine::headless(root, GAME, Some(BASE), [1280, 720], false)?;
    let views: Pictures = e.a.toml("pictures.toml")?;
    let dir = root.join("cache/recipes");
    for n in names(&e.a.game.clone())?.iter().filter(|n| only.is_none_or(|o| o == *n)) {
        // Die erste feste Ansicht zeigt, worum es geht. Ohne sie: der Blick des Spiels nach einer Sekunde
        let own = Picture::plain(n, 1.0);
        let view = views.picture.iter().find(|p| p.scene == *n).unwrap_or(&own);
        let (img, ms) = view.shoot(&mut e)?;
        let picture = dir.join(format!("{n}.png"));
        img.save(&picture)?;
        let eye = Eye { pos: view.cam, target: view.target, fov: view.fov, debug: 0 };
        let mut passes = timing::measure(&mut e, &eye, 20)?;
        passes.sort_by(|a, b| b.1.total_cmp(&a.1));
        passes.truncate(4);
        let vram_mb = e.gpu.memory().0 as f32 / 1e6;
        let c = Cost { gpu_ms: ms, vram_mb, picture, passes };
        std::fs::write(dir.join(format!("{n}.json")), serde_json::to_vec_pretty(&c)?)?;
        println!("{n:<14}{ms:5.1} ms");
    }
    Ok(())
}
