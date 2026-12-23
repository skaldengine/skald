//! Ein Paket für sich allein prüfen. Dafür entsteht unter `cache/package/` ein Spiel, das nur dieses Paket benutzt und
//! dessen Beispielszenen und Testspieler enthält.
use crate::tools;
use anyhow::{Context, Result, ensure};
use skald_core::files::Workspace;
use skald_packages::Package;
use std::path::Path;

pub fn run(root: &Workspace, name: &str) -> Result<()> {
    let from = root.join("packages").join(name);
    ensure!(from.join("package.toml").exists(), "There is no packages/{name}/package.toml");
    let p = Package::read(&from)?;
    let dir = root.join("cache/package").join(name);
    if dir.exists() {
        std::fs::remove_dir_all(&dir).with_context(|| format!("{} is in use", dir.display()))?;
    }
    for d in ["scenes", "scripts", "bots"] {
        copy(&from.join(d), &dir.join(d))?;
    }
    let first =
        skald_core::files::list(dir.join("scenes")).into_iter().find(|f| f.extension().is_some_and(|x| x == "toml"));
    let first = first
        .with_context(|| format!("packages/{name}/scenes has no example. Without one nobody sees what it does"))?;
    let start = first.file_stem().unwrap_or_default().to_string_lossy();
    let v = p.info.version.0;
    let info = format!(
        "title = \"{name}\"\nstart = \"{start}\"\nheight = \"\"\n[packages]\n{name} = \"{}.{}.{}\"\n",
        v[0], v[1], v[2]
    );
    std::fs::write(dir.join("game.toml"), info)?;
    if !dir.join("materials.toml").exists() {
        std::fs::write(dir.join("materials.toml"), "")?;
    }
    let game = format!("../cache/package/{name}");
    let bad = tools::check(root, &game, true)?;
    bad.iter().for_each(|e| println!("{e}"));
    ensure!(bad.is_empty(), "{} mistakes in the package {name}", bad.len());
    println!("{name} {}: files and example scenes are fine", p.info.version);
    if dir.join("bots").exists() {
        let o = tools::TestOpts { bot: None, jobs: Some(2) };
        let r = tools::test(root, &game, o, |r| println!("{}", r.line()))?;
        ensure!(r.iter().all(|r| r.ok), "a bot of the package {name} failed");
    }
    Ok(())
}
fn copy(from: &Path, to: &Path) -> Result<()> {
    for f in skald_core::files::walk(from) {
        let p = to.join(f.strip_prefix(from)?);
        std::fs::create_dir_all(p.parent().unwrap())?;
        std::fs::copy(&f, p)?;
    }
    Ok(())
}
