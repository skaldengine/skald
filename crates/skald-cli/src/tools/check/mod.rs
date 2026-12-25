//! `skald check`: alles prüfen, was ohne Grafikkarte geht.
mod arms;
mod cars;
mod cutscenes;
mod folders;
mod ground;
mod hooks;
mod lands;
mod length;
mod modules;
mod places;
mod scenes;
pub mod screens;
mod sims;
mod sounds;
mod story;

use anyhow::Result;
use skald_core::files::Workspace;
use skald_core::{
    assets::Assets,
    files,
    script::{compile, gather},
};
use skald_render::Shelf;
use sounds::Sounds;
use std::collections::BTreeSet;

/// Sortiert und ohne Wiederholungen
type Errors = BTreeSet<String>;

/// Rückgabe: Fehlerliste. `all`: jede fehlende Datei einzeln statt nur der ersten
pub fn check(root: &Workspace, game: &str, all: bool) -> Result<Vec<String>> {
    let mut a = Assets::open(root, game)?;
    let mut err = Errors::new();
    let own = files::walk(&a.game).into_iter().filter(|p| Workspace::is_source(&a.game, p));
    let lua: Vec<_> = own.filter(|p| p.extension().is_some_and(|x| x == "luau")).collect();
    for f in &lua {
        if let Err(e) = compile(f) {
            err.insert(format!("{e:#}"));
        }
    }
    if let Err(e) = crate::perf::limits(&a) {
        err.insert(format!("{e:#}"));
    }
    if let Err(e) = shaders(root, &a, &mut err) {
        err.insert(format!("{e:#}"));
    }
    // Pakete: ihre Skripte, und was zwei von ihnen zugleich mitbringen
    err.extend(a.packs.clashes());
    err.extend(gather(&a.packs).failed);
    err.extend(a.packs.misplaced(&a.info.replaces));
    for f in a.packs.dirs().filter(|d| !d.starts_with(&a.game)).flat_map(files::walk) {
        if f.extension().is_some_and(|x| x == "luau")
            && let Err(e) = compile(&f)
        {
            err.insert(format!("{e:#}"));
        }
    }
    let hooks: Option<Vec<Vec<String>>> =
        lua.iter().map(|f| hooks::hooks(&files::read_to_string(f).unwrap_or_default())).collect();
    let sounds = Sounds::find(&a);
    sounds.named(&a, &mut err);
    err.extend(ground::missing(&a));
    cutscenes::cutscenes(&a, &sounds, hooks.map(|h| h.concat()).as_deref(), &mut err);
    lands::lands(&a, &mut err);
    sims::sims(&a, &mut err);
    folders::folders(&a, &mut err);
    arms::packages(&a, &sounds, &mut err);
    screens::screens(&a, &mut err);
    // Ohne vollständige Modelle lässt sich keine Szene starten
    if scenes::models(&mut a, all, &mut err) {
        scenes::scenes(&a, &sounds, &mut err);
        if let Err(e) = arms::arms(&a, &sounds, &mut err) {
            err.insert(format!("{e:#}"));
        }
        if let Err(e) = story::story(&a, &lua, &sounds, &mut err) {
            err.insert(format!("{e:#}"));
        }
    }
    Ok(err.into_iter().collect())
}
/// Shader des Spiels für 3D: übersetzen und gegen die Materialien halten, die sie benutzen. Alles, was nicht stimmt, auf
/// einmal
fn shaders(root: &Workspace, a: &Assets, err: &mut Errors) -> Result<()> {
    let shelf = Shelf::load(&a.shaders());
    let mut all = vec![shelf.prove(&crate::boot::shaders(root))];
    all.extend(a.materials()?.iter().map(|m| shelf.check(std::slice::from_ref(m))));
    all.push(skald_core::effects::Library::load(a)?.fit(&shelf));
    err.extend(all.into_iter().filter_map(Result::err).map(|e| format!("{e:#}")));
    Ok(())
}
/// Was kein Fehler ist, aber oft einer wird
pub fn hints(root: &Workspace, game: &str) -> Result<Vec<String>> {
    let a = Assets::open(root, game)?;
    let mut v = length::long_files(&a, game);
    v.extend(ground::hints(&a));
    v.extend(sims::hints(&a));
    v.extend(cars::hints(&a));
    v.extend(modules::hints(&a, &Sounds::find(&a)));
    // Ein Effekt läuft auch ohne sein Volumen, nur fehlt ihm der Rauch
    let smoke = a.volumes()?.into_iter().map(|n| format!("volumes/{n}.vol"));
    v.extend(
        smoke
            .filter(|f| !files::exists(a.cook.source(f)))
            .map(|f| format!("Hint: {f} is missing. The effect that names it runs, but without its smoke and fire")),
    );
    Ok(v)
}

#[cfg(test)]
mod tests;
