//! `skald check`: alles prüfen, was ohne Grafikkarte geht.
mod cutscenes;
mod ground;
mod hooks;
mod length;
mod modules;
mod scenes;
mod sounds;
mod story;

use anyhow::Result;
use skald_core::files::Workspace;
use skald_core::{assets::Assets, files, script::compile};
use sounds::Sounds;
use std::collections::BTreeSet;

/// Sortiert und ohne Wiederholungen
type Errors = BTreeSet<String>;

/// Rückgabe: Fehlerliste. `all`: jede fehlende Datei einzeln statt nur der ersten
pub fn check(root: &Workspace, game: &str, all: bool) -> Result<Vec<String>> {
    let mut a = Assets::open(root, game)?;
    let mut err = Errors::new();
    let lua: Vec<_> = files::walk(&a.game).into_iter().filter(|p| p.extension().is_some_and(|x| x == "luau")).collect();
    for f in &lua {
        if let Err(e) = compile(f) {
            err.insert(format!("{e:#}"));
        }
    }
    let hooks: Option<Vec<Vec<String>>> =
        lua.iter().map(|f| hooks::hooks(&files::read_to_string(f).unwrap_or_default())).collect();
    let sounds = Sounds::find(&a);
    sounds.named(&a, &mut err);
    err.extend(ground::missing(&a));
    cutscenes::cutscenes(&a, &sounds, hooks.map(|h| h.concat()).as_deref(), &mut err);
    // Ohne vollständige Modelle lässt sich keine Szene starten
    if scenes::models(&mut a, all, &mut err) {
        scenes::scenes(&a, &sounds, &mut err);
        if let Err(e) = story::story(&a, &lua, &sounds, &mut err) {
            err.insert(format!("{e:#}"));
        }
    }
    Ok(err.into_iter().collect())
}
/// Was kein Fehler ist, aber oft einer wird
pub fn hints(root: &Workspace, game: &str) -> Result<Vec<String>> {
    let a = Assets::open(root, game)?;
    let mut v = length::long_files(&a, game);
    v.extend(ground::hints(&a));
    v.extend(modules::hints(&a, &Sounds::find(&a)));
    Ok(v)
}
