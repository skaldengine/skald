//! Alle Beispiele einmal aufnehmen und messen. Braucht die Grafikkarte für sich allein.
use super::{BASE, Cost, Kitchen, names};
use crate::{
    engine::{Engine, measure as timing},
    views::{self, Picture},
};
use anyhow::{Result, ensure};
use std::path::Path;

/// `only`: nur dieses Beispiel
pub fn measure(home: &Path, only: Option<&str>) -> Result<()> {
    let k = Kitchen::find(home)?;
    ensure!(
        k.runs(),
        "The recipes here are only for reading, their models are missing. Measuring needs the repository of Skald."
    );
    let (root, game) = k.game(home);
    let mut e = Engine::headless(&root, &game, Some(BASE), [1280, 720], false)?;
    let views = views::load(&e.a)?;
    let dir = root.join("cache/recipes");
    for n in names(&e.a.game.clone())?.iter().filter(|n| only.is_none_or(|o| o == *n)) {
        // Die erste feste Ansicht zeigt, worum es geht. Ohne sie: der Blick des Spiels nach einer Sekunde
        let own = Picture::plain(n, 1.0);
        let view = views.iter().find(|p| p.scene == *n).unwrap_or(&own);
        let (img, eye) = view.shoot(&mut e)?;
        let picture = dir.join(format!("{n}.png"));
        img.save(&picture)?;
        let passes = timing::measure(&mut e, &eye, 20)?;
        let ms = passes.total;
        let mut passes = passes.passes;
        passes.sort_by(|a, b| b.1.total_cmp(&a.1));
        passes.truncate(4);
        let vram_mb = e.gpu.memory().0 as f32 / 1e6;
        let c = Cost { gpu_ms: ms, vram_mb, picture, passes };
        std::fs::write(dir.join(format!("{n}.json")), serde_json::to_vec_pretty(&c)?)?;
        println!("{n:<14}{ms:5.1} ms");
    }
    Ok(())
}
