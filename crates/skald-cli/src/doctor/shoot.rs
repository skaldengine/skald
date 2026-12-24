//! Ein Durchlauf für den Bericht: feste Ansichten rendern, messen und jede sofort sichern, falls die nächste abstürzt.
use crate::{
    engine::{
        Engine,
        measure::{measure, r2},
    },
    views,
};
use anyhow::Result;
use serde_json::{Value, json};
use skald_core::files::Workspace;
use std::{
    io::Write,
    path::{Path, PathBuf},
};

/// Eine Zeile je Bild
pub const LOG: &str = "views.jsonl";
/// Breite und Höhe der Bilder
const SIZE: [u32; 2] = [1280, 720];

pub struct Shot {
    pub facts: Value,
    pub file: PathBuf,
}
impl Shot {
    pub fn read(dir: &Path) -> Result<Vec<Self>> {
        let t = std::fs::read_to_string(dir.join(LOG)).unwrap_or_default();
        let one = |(i, l): (usize, &str)| Some(Self { facts: serde_json::from_str(l).ok()?, file: picture(dir, i) });
        Ok(t.lines().enumerate().filter_map(one).collect())
    }
}
fn picture(dir: &Path, i: usize) -> PathBuf {
    dir.join(format!("{i:02}.jpg"))
}

pub fn run(root: &Workspace, game: &str, validate: bool, dir: &Path, n: usize) -> Result<()> {
    let mut e = Engine::headless(root, game, None, SIZE, validate)?;
    let mut views = views::load(&e.a)?;
    // Szenen, die `[build] leave_out` nennt, sind in einem fertigen Spiel nicht dabei
    views.retain(|v| e.a.has(&format!("scenes/{}.toml", v.scene)));
    let mut log = std::fs::File::create(dir.join(LOG))?;
    for (i, v) in views.iter().take(n).enumerate() {
        let (img, eye) = v.shoot(&mut e)?;
        let t = measure(&mut e, &eye, if validate { 2 } else { 24 })?;
        img.save(&picture(dir, i))?;
        let messages = e.gpu.messages.0.lock().clone();
        let passes: Vec<_> = t.passes.iter().map(|p| json!([p.0, r2(p.1)])).collect();
        let facts = json!({
            "name": v.name, "scene": v.scene, "gpu_ms": r2(t.total), "passes": passes,
            "memory_mb": e.gpu.memory().0 >> 20, "validation": messages,
        });
        writeln!(log, "{facts}")?;
    }
    Ok(())
}
