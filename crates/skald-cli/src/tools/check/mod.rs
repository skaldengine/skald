mod arms;
mod cars;
mod cutouts;
mod cutscenes;
mod effects;
mod folders;
mod ground;
mod hooks;
mod images;
mod lands;
mod length;
mod marks;
mod modules;
mod pictures;
mod places;
mod scenes;
pub mod screens;
mod sims;
mod sounds;
mod story;
mod videos;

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

type Errors = BTreeSet<String>;

pub fn check(root: &Workspace, game: &str, all: bool) -> Result<Vec<String>> {
    let mut a = Assets::open(root, game)?.steadied();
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
    err.extend(a.packs.clashes());
    err.extend(gather(&a.packs).failed);
    err.extend(a.packs.misplaced(&a.info.replaces));
    for f in a.packs.list.iter().filter(|p| !p.dir.starts_with(&a.game)).flat_map(|p| p.walk("")) {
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
    ground::skies(&a, &mut err);
    pictures::pictures(&a, &mut err);
    videos::videos(&a, &lua, &mut err);
    cutscenes::cutscenes(&a, &sounds, hooks.map(|h| h.concat()).as_deref(), &mut err);
    lands::lands(&a, &mut err);
    sims::sims(&a, &mut err);
    folders::folders(&a, &mut err);
    arms::packages(&a, &sounds, &mut err);
    screens::screens(&a, &mut err);
    if scenes::models(&mut a, all, &mut err) {
        scenes::scenes(&a, &sounds, &mut err);
        if let Err(e) = arms::arms(&a, &sounds, &mut err) {
            err.insert(format!("{e:#}"));
        }
        if let Err(e) = story::story(&a, &lua, &sounds, &mut err) {
            err.insert(format!("{e:#}"));
        }
    }
    Ok(once(err))
}
fn once(all: Errors) -> Vec<String> {
    let told: Vec<String> =
        all.iter().filter_map(|e| e.strip_prefix("Scene '")?.split_once("': ")).map(|t| t.1.into()).collect();
    all.into_iter().filter(|e| !told.contains(e)).collect()
}
fn shaders(root: &Workspace, a: &Assets, err: &mut Errors) -> Result<()> {
    let shelf = Shelf::load(&a.shaders());
    let mut all = vec![shelf.prove(&crate::boot::shaders(root))];
    all.extend(a.materials()?.iter().map(|m| shelf.check(std::slice::from_ref(m))));
    all.push(skald_core::effects::Library::load(a)?.fit(&shelf));
    err.extend(all.into_iter().filter_map(Result::err).map(|e| format!("{e:#}")));
    Ok(())
}
pub fn hints(root: &Workspace, game: &str) -> Result<Vec<String>> {
    let a = Assets::open(root, game)?;
    let mut v = length::long_files(&a, game);
    v.extend(super::upgrade::hint(root, game));
    v.extend(scenes::hints(&a));
    v.extend(ground::hints(&a));
    v.extend(sims::hints(&a));
    v.extend(cars::hints(&a));
    v.extend(cutouts::hints(&a));
    v.extend(marks::hints(&a));
    v.extend(effects::hints(&a));
    v.extend(images::hints(&a));
    v.extend(modules::hints(&a, &Sounds::find(&a)));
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
