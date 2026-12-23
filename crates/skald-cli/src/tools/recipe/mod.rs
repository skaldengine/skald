//! `skald recipe`: laufende Beispiele aus der Laborwelt, mit Bild und Kosten. Jede Szene dort zeigt ein Thema der
//! Engine. Entsteht aus den Dateien selbst und ist deshalb nie veraltet.
mod excerpt;
mod measure;

pub use measure::measure;

use anyhow::{Context, Result, bail};
use excerpt::Excerpt;
use serde::{Deserialize, Serialize};
use std::path::{Path, PathBuf};

/// Hier stehen die Beispiele
const GAME: &str = "labor";
/// Diese Szene ist die gemeinsame Grundlage. Was es schon in ihr gibt, ist keine Besonderheit
const BASE: &str = "start";

/// Was `skald recipe --measure` über eine Szene herausgefunden hat
#[derive(Serialize, Deserialize)]
struct Cost {
    gpu_ms: f32,
    vram_mb: f32,
    picture: PathBuf,
    /// Teuerste Abschnitte des Bildes
    passes: Vec<(String, f32)>,
}

/// Ohne `topic`: alle Beispiele mit einem Satz dazu
pub fn recipe(root: &Path, topic: Option<&str>) -> Result<String> {
    let home = root.join("games").join(GAME);
    let names = names(&home)?;
    let Some(t) = topic else {
        let row = |n: &String| {
            let ms = cost(root, n).map_or(String::new(), |c| format!("{:5.1} ms  ", c.gpu_ms));
            Ok(format!("{n:<14}{ms}{}\n", first(&Excerpt::read(&home, n, BASE)?.about)))
        };
        let all: String = names.iter().map(row).collect::<Result<_>>()?;
        return Ok(format!("{all}\nskald recipe <name> shows one of them with its files, keys, picture and cost\n"));
    };
    let hits = |n: &&String| *n == t || Excerpt::read(&home, n, BASE).is_ok_and(|e| e.mentions(t));
    let found: Vec<_> = names.iter().filter(hits).collect();
    let name = match found[..] {
        [] => bail!("No recipe for '{t}'. Available: {}", names.join(", ")),
        _ if names.iter().any(|n| n == t) => t,
        [n] => n,
        _ => bail!("Several recipes use '{t}': {}", found.into_iter().cloned().collect::<Vec<_>>().join(", ")),
    };
    let mut out = Excerpt::read(&home, name, BASE)?.text();
    out += &match cost(root, name) {
        Some(c) => {
            let p: Vec<_> = c.passes.iter().map(|(n, ms)| format!("{n} {ms:.1}")).collect();
            let (ms, mb) = (c.gpu_ms, c.vram_mb);
            format!(
                "## Cost\n{ms:.1} ms at 1280 × 720 ({} ms), {mb:.0} MB\nPicture: {}\n",
                p.join(", "),
                c.picture.display()
            )
        }
        None => "## Cost\nNot measured on this computer yet: skald recipe --measure\n".into(),
    };
    out += &format!("## Run it\nskald --game {GAME} dev --scene {name}\nskald --game {GAME} test {name}\n");
    out += &format!("({} tokens)\n", crate::commands::cost::text(&out.as_str().into()));
    Ok(out)
}
fn names(home: &Path) -> Result<Vec<String>> {
    let dir = home.join("scenes");
    let list = std::fs::read_dir(&dir)
        .with_context(|| format!("The examples are part of the repository, but {} is missing", dir.display()))?;
    let mut v: Vec<String> = list
        .filter_map(|f| Some(f.ok()?.file_name().to_str()?.strip_suffix(".toml")?.to_string()))
        .filter(|n| n != BASE)
        .collect();
    v.sort();
    Ok(v)
}
fn cost(root: &Path, name: &str) -> Option<Cost> {
    serde_json::from_slice(&std::fs::read(root.join(format!("cache/recipes/{name}.json"))).ok()?).ok()
}
/// Der erste Satz
fn first(t: &str) -> &str {
    t.split_once(". ").map_or(t, |p| p.0).trim_end_matches('.')
}
