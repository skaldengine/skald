//! Hinweis auf Szenen, die niemand mehr gern öffnet. Kein Fehler.
use anyhow::Result;
use skald_core::assets::Assets;
use skald_core::files::Workspace;
use skald_edit::{LONG, Project};

pub fn long_files(root: &Workspace, game: &str) -> Result<Vec<String>> {
    let a = Assets::open(root, game)?;
    let mut p = Project::new(&a.game);
    let mut v = vec![];
    for s in a.list("scenes", "toml") {
        // Was sich nicht lesen lässt, hat `check` schon gemeldet
        if p.open_scene(&s).is_err() {
            continue;
        }
        for f in p.scene_files(&s) {
            let (lines, _) = p.length(&f);
            if lines > LONG {
                v.push(format!(
                    "Hint: {f} has {lines} lines. 'skald --game {game} scene split --scene {s}' divides it"
                ));
            }
        }
    }
    Ok(v)
}
