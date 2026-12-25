//! `skald recipe`: laufende Beispiele mit Bild und Kosten. Jede Szene zeigt ein Thema der Engine. Entsteht aus den
//! Dateien selbst und ist deshalb nie veraltet. Im Repository gehören sie zu einem ganzen Spiel, eine installierte
//! Engine hat nur ihre Texte.
mod excerpt;
mod measure;
mod ready;

pub use measure::measure;
pub use ready::save;

use anyhow::{Context, Result, bail, ensure};
use excerpt::Excerpt;
use serde::{Deserialize, Serialize};
use skald_core::files::{MARK, Workspace};
use std::path::{Path, PathBuf};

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

/// Wo die Beispiele stehen
struct Kitchen {
    dir: PathBuf,
}
impl Kitchen {
    /// `recipes/` neben der Engine, in ihrem Repository der Ordner, den `skald.toml` nennt
    fn find(home: &Path) -> Result<Self> {
        let mut dir = home.join("recipes");
        if let Ok(t) = std::fs::read_to_string(home.join(MARK)) {
            let t: toml::Table = t.parse().with_context(|| format!("error in {MARK}"))?;
            if let Some(d) = t.get("recipes").and_then(|d| d.as_str()) {
                dir = home.join(d);
            }
        }
        ensure!(
            dir.is_dir(),
            "The recipes belong to the engine, but {} is missing. Unpack Skald again.",
            dir.display()
        );
        Ok(Self { dir })
    }
    fn game(&self, home: &Path) -> (Workspace, String) {
        Workspace::of(home, &self.dir)
    }
    /// Sind auch die Modelle da?
    fn runs(&self) -> bool {
        self.dir.join("models").is_dir()
    }
}

/// `home`: Ordner der Engine. Ohne `topic`: alle Beispiele mit einem Satz dazu
pub fn recipe(home: &Path, topic: Option<&str>) -> Result<String> {
    if let Some(t) = topic.and_then(ready::text) {
        return Ok(t);
    }
    let k = Kitchen::find(home)?;
    let ((root, game), from) = (k.game(home), k.dir.strip_prefix(home).unwrap_or(&k.dir).to_string_lossy());
    let (root, home) = (&*root, k.dir.clone());
    let names = names(&home)?;
    let Some(t) = topic else {
        let row = |n: &String| {
            let ms = cost(root, n).map_or(String::new(), |c| format!("{:5.1} ms  ", c.gpu_ms));
            Ok(format!("{n:<14}{ms}{}\n", first(&Excerpt::read(&home, n, BASE)?.about)))
        };
        let all: String = names.iter().map(row).collect::<Result<_>>()?;
        return Ok(format!(
            "{all}\n{}\nskald recipe <name> shows one of them with its files, keys, picture and cost\n",
            ready::list()
        ));
    };
    let hits = |n: &&String| *n == t || Excerpt::read(&home, n, BASE).is_ok_and(|e| e.mentions(t));
    let found: Vec<_> = names.iter().filter(hits).collect();
    let name = match found[..] {
        [] => {
            let none = || format!("No recipe for '{t}'. Available: {}, {}", names.join(", "), ready::names());
            return ready::mentions(t).with_context(none);
        }
        _ if names.iter().any(|n| n == t) => t,
        [n] => n,
        _ => bail!("Several recipes use '{t}': {}", found.into_iter().cloned().collect::<Vec<_>>().join(", ")),
    };
    let mut out = Excerpt::read(&home, name, BASE)?.text(&from);
    if !k.runs() {
        let at = home.display();
        out +=
            &format!("## Everything\nThe whole scene is {at}/scenes/{name}.toml, its script ../scripts/{name}.luau\n");
        out += &format!("({} tokens)\n", crate::commands::cost::text(&out.as_str().into()));
        return Ok(out);
    }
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
    out += &format!("## Run it\nskald --game {game} dev --scene {name}\nskald --game {game} test {name}\n");
    out += &format!("({} tokens)\n", crate::commands::cost::text(&out.as_str().into()));
    Ok(out)
}
fn names(home: &Path) -> Result<Vec<String>> {
    let dir = home.join("scenes");
    let list = std::fs::read_dir(&dir).with_context(|| format!("{} is missing", dir.display()))?;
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

#[cfg(test)]
mod tests {
    #[test]
    fn every_scene_of_the_laboratory_is_a_recipe() {
        let home = crate::boot::home().unwrap();
        let all = super::recipe(&home, None).unwrap();
        assert!(all.lines().count() > 50, "{all}");
        let one = super::recipe(&home, Some("animation")).unwrap();
        assert!(one.contains("tests/lab/") || one.contains("tests\\lab"), "{one}");
    }
}
