use super::{fetch, shop::Shop};
use crate::tools;
use anyhow::{Context, Result, bail, ensure};
use skald_core::files;
use skald_edit::{
    Project,
    actions::{Answer, Args},
    json,
};
use skald_packages::{NAMES, Package, Packages, contents::Contents, lock, valid_name};
use std::{fs, mem, path::Path};

pub fn check(shop: &mut Shop, args: &Args) -> Result<Answer> {
    let name = args.text("name").unwrap_or_default();
    ensure!(valid_name(name), "'{name}' cannot be a package. {NAMES}");
    let from = shop.root.join("packages").join(name);
    ensure!(from.join("package.toml").exists(), "there is no packages/{name}/package.toml");
    let package = Package::read(&from)?;
    let contents = Contents::read(&from)?;
    let hidden = contents.hidden.iter().map(|h| format!("{h} begins with a dot, no game loads it"));
    let mut warnings: Vec<String> = hidden.collect();
    let unfound = contents.unfound(&package.info).into_iter();
    warnings.extend(unfound.map(|u| {
        format!("package.toml says uses = [\"{u}\"], but nothing in the package uses it. Take the word out if so")
    }));
    let unsaid = contents.unsaid(&package.info).into_iter();
    let mut bad: Vec<String> = unsaid
        .map(|u| {
            format!("the package uses the {u} without saying so. Write uses = [\"{u}\"] above [needs] in package.toml")
        })
        .collect();
    if package.info.format < 2 { &mut warnings } else { &mut bad }.extend(contents.problems.iter().cloned());
    let dir = shop.root.join("cache/package").join(name);
    lay_out(&from, &dir, &package)?;
    let (answer, changes) = fetched(shop, &dir, args).with_context(|| format!("what {name} needs is missing"))?;
    ensure!(changes.is_empty(), "{}", changes.join("\n"));
    if answer.more.contains_key("ask") {
        return Ok(answer);
    }
    warnings.extend(answer.warnings);
    let game = format!("../cache/package/{name}");
    bad.extend(tools::check(&shop.root, &game, true)?);
    ensure!(bad.is_empty(), "{}\n{} mistakes in the package {name}", bad.join("\n"), bad.len());
    let mut bots = vec![];
    if dir.join("bots").exists() {
        let say = shop.say;
        let all = tools::TestOpts { jobs: Some(2), ..Default::default() };
        let results = tools::test(&shop.root, &game, all, |r| say(&r.line()))?;
        if results.iter().any(|r| !r.ok) {
            bail!("a bot of the package {name} failed");
        }
        bots.extend(results.into_iter().map(|r| r.bot));
    }
    let mut answer = Answer::with("package", json!(format!("{name} {}", package.info.version)));
    answer.more.insert("fine".into(), json!(["files", "example scenes"]));
    answer.more.insert("bots".into(), json!(bots));
    answer.more.insert("brings".into(), json!(contents.brings));
    answer.more.insert("uses".into(), json!(contents.all_uses(&package.info)));
    answer.warnings = warnings;
    Ok(answer)
}
fn lay_out(from: &Path, dir: &Path, package: &Package) -> Result<()> {
    let name = &package.info.name;
    let old = fs::read(dir.join(lock::FILE)).ok();
    if dir.exists() {
        fs::remove_dir_all(dir).with_context(|| format!("{} is in use", dir.display()))?;
    }
    for d in ["scenes", "scripts", "bots"] {
        copy(&from.join(d), &dir.join(d))?;
    }
    copy(&from.join("example"), dir)?;
    let first = files::list(dir.join("scenes")).into_iter().find(|f| f.extension().is_some_and(|x| x == "toml"));
    let first = first
        .with_context(|| format!("packages/{name}/scenes has no example. Without one nobody sees what it does"))?;
    let start = first.file_stem().unwrap_or_default().to_string_lossy();
    let version = package.info.version;
    let info = format!("title = \"{name}\"\nstart = \"{start}\"\nheight = \"\"\n[packages]\n{name} = \"{version}\"\n");
    fs::write(dir.join("game.toml"), info)?;
    if let Some(old) = old {
        fs::write(dir.join(lock::FILE), old)?;
    }
    if !dir.join("materials.toml").exists() {
        fs::write(dir.join("materials.toml"), "")?;
    }
    Ok(())
}
fn fetched(shop: &mut Shop, dir: &Path, args: &Args) -> Result<(Answer, Vec<String>)> {
    let before = mem::replace(&mut shop.game, Ok(Project::new(dir)));
    let answer = fetch::fetch(shop, &Args(args.0.iter().filter(|a| a.0 == "yes").map(own).collect()));
    let answer = answer.and_then(|answer| {
        shop.save()?;
        if answer.more.contains_key("ask") {
            return Ok((answer, vec![]));
        }
        let state = shop.state()?;
        Ok((answer, Packages::take(&shop.places()?, &state.packages, &state.lock)?.changes()))
    });
    shop.game = before;
    answer
}
fn own((key, value): (&String, &skald_edit::Value)) -> (String, skald_edit::Value) {
    (key.clone(), value.clone())
}
fn copy(from: &Path, to: &Path) -> Result<()> {
    for f in files::walk(from) {
        let p = to.join(f.strip_prefix(from)?);
        fs::create_dir_all(p.parent().context("no folder")?)?;
        fs::copy(&f, p)?;
    }
    Ok(())
}
