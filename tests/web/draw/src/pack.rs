use anyhow::{Context, Result, ensure};
use skald_asset::Format;
use skald_core::{
    assets::Assets,
    files::{Workspace, Writer, list},
};
use std::{
    collections::BTreeMap,
    path::{Path, PathBuf},
};

#[allow(dead_code)]
#[path = "../../../../crates/skald-cli/src/tools/build/sound.rs"]
mod sound;
#[allow(dead_code)]
#[path = "../../../../crates/skald-cli/src/tools/build/texts.rs"]
mod texts;

pub fn game(home: &Path, kind: &str, name: &str) -> Result<(Workspace, String)> {
    let game = home.join("cache/web/games").join(name);
    if !game.exists() {
        skald_start::create(&game, name, skald_start::kind(kind)?)?;
    }
    Ok(Workspace::of(home, &game))
}

pub fn pack(home: &Path, kind: &str, name: &str, to: &Path) -> Result<()> {
    let (root, name) = game(home, kind, name)?;
    let a = Assets::open(&root, &name)?;
    ensure!(a.is_flat_game() && a.packs.list.is_empty(), "Only 2D games without packages can be packed for this page.");
    let mut all: BTreeMap<String, PathBuf> = BTreeMap::new();
    for f in texts::shipped(&a.game) {
        let rel = f.strip_prefix(&a.game)?.to_string_lossy().replace('\\', "/");
        all.insert(format!("games/{name}/{rel}"), f);
    }
    for f in list(a.game.join("bots")) {
        all.insert(format!("games/{name}/bots/{}", f.file_name().unwrap_or_default().to_string_lossy()), f);
    }
    let fonts = a.kit.desc.font.values().flat_map(|d| d.files.iter().chain(d.language.values().flatten()));
    for rel in fonts.map(|f| format!("fonts/{f}")).chain(["font.json".into()]) {
        let from = a.cook.source(&rel);
        if from.is_file() {
            all.insert(format!("cache/cooked/{rel}"), from);
        }
    }
    a.cook.table("font", Format::R8)?;
    all.insert("cache/cooked/font.skt".into(), a.cook.cooked.join("font.skt"));
    for m in a.needs(None)?.models {
        a.mesh(&m)?;
        all.insert(format!("cache/cooked/{m}.skm"), a.cook.mesh_files(&m).1);
        all.extend(a.cook.beside_mesh(&m).into_iter().map(|(from, n)| (format!("cache/cooked/{n}"), from)));
    }
    for (from, n) in sound::cook(&a)? {
        all.insert(format!("cache/cooked/sounds/{n}"), from);
    }
    let folder = to.parent().context("the file needs a folder")?;
    let stem = to.file_stem().unwrap_or_default().to_string_lossy();
    std::fs::create_dir_all(folder)?;
    let mut w = Writer::new(folder, &stem, None);
    for (path, from) in &all {
        let bytes = std::fs::read(from).with_context(|| format!("could not read {}", from.display()))?;
        println!("{:>8} {path}", bytes.len());
        w.add(path, &bytes)?;
    }
    let made = w.finish()?;
    ensure!(made.len() == 1, "The game became {} files, one is expected.", made.len());
    ensure!(to.is_file(), "{} was not written, but {}", to.display(), made[0].file);
    println!("{} files in {}, {} KB", all.len(), made[0].file, std::fs::metadata(to)?.len() / 1024);
    Ok(())
}
