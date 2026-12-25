use super::{
    add::told,
    shop::{Shop, State, changed},
    source::Got,
    stock::{list_of, place},
};
use anyhow::{Context, Result, bail, ensure};
use skald_core::files;
use skald_edit::{
    actions::{Answer, Args},
    json,
};
use skald_packages::{
    Lock, Locked, Package, Packages,
    choose::SKALD,
    contents::Contents,
    is_hidden,
    source::{Asked, Origin},
    sum::Sum,
};
use std::{
    fs,
    path::{Path, PathBuf},
};

pub fn own(shop: &mut Shop, args: &Args) -> Result<Answer> {
    let name = args.text("name").unwrap_or_default().to_string();
    let state = shop.state()?;
    if args.yes("back") { back(shop, &state, &name, args) } else { copy(shop, &state, &name, args) }
}
fn copy(shop: &mut Shop, state: &State, name: &str, args: &Args) -> Result<Answer> {
    let places = shop.places()?;
    let packs = Packages::take(&places, &state.packages, &state.lock)?;
    let Some(p) = packs.list.iter().find(|p| p.info.name == name) else {
        bail!("this game does not use '{name}'. 'skald package list' shows what it uses");
    };
    let Some(locked) = &p.locked else { bail!("{name} is a folder of yours already: {}", told(&p.dir)) };
    let to = places.game.join("packages").join(name);
    ensure!(!to.exists(), "{} is in the way and has no package.toml. Move it somewhere else", told(&to));
    let mine = Locked { from: Origin::Folder, tag: None, commit: None, sum: None, ..locked.clone() };
    let lock = with(&state.lock, mine);
    let label = format!("Own {name}");
    let mut answer = Answer { changed: changed(state, &state.packages, &lock), ..Answer::default() };
    answer.more.insert("folder".into(), json!(told(&to)));
    if args.yes("dry") {
        answer.more.insert("dry".into(), json!(true));
        return Ok(answer);
    }
    let stage = files::beside(&to);
    let done = put(&p.dir, &stage).and_then(|()| Ok(fs::rename(&stage, &to)?));
    if done.is_err() {
        fs::remove_dir_all(&stage).ok();
    }
    done.with_context(|| format!("{name} was not copied to {}", told(&to)))?;
    shop.write(&label, state, &state.packages, &lock)?;
    answer.more.insert("back".into(), json!(format!("skald package own {name} --back")));
    answer.undo = Some(label);
    Ok(answer)
}
fn put(from: &Path, to: &Path) -> Result<()> {
    for file in Contents::read(from)?.files {
        let at = to.join(&file.path);
        fs::create_dir_all(at.parent().context("no folder")?)?;
        fs::copy(from.join(&file.path), at)?;
    }
    Ok(())
}
fn with(lock: &Lock, new: Locked) -> Lock {
    let mut lock = lock.clone();
    lock.package.retain(|l| l.name != new.name);
    lock.package.push(new);
    lock
}
fn back(shop: &mut Shop, state: &State, name: &str, args: &Args) -> Result<Answer> {
    let places = shop.places()?;
    let packs = Packages::take(&places, &state.packages, &state.lock)?;
    let dir = places.game.join("packages").join(name);
    let p = packs.list.iter().find(|p| p.info.name == name && p.dir == dir);
    let p = p.with_context(|| format!("there is no folder packages/{name} in this game that could go back"))?;
    let loose = files::walk(&dir).into_iter().find(|f| f.strip_prefix(&dir).is_ok_and(is_hidden));
    let loose = loose.or_else(|| Some(dir.join(".git")).filter(|d| d.exists()));
    if let Some(file) = loose {
        bail!("{} was not published with {name} and would be lost. Move it somewhere else first", told(&file));
    }
    let sum = Sum::of_folder(&dir)?;
    let (locked, warnings) = published(shop, state, &packs, p, &sum)?;
    ensure!(
        locked.sum.as_ref() == Some(&sum),
        "packages/{name} is not as it was published, going back would lose your changes. Move the folder somewhere \
         else, then 'skald package fetch' takes the published one"
    );
    let lock = with(&state.lock, locked);
    let mut answer = Answer { changed: changed(state, &state.packages, &lock), warnings, ..Answer::default() };
    answer.more.insert("deleted".into(), json!(told(&dir)));
    if args.yes("dry") {
        answer.more.insert("dry".into(), json!(true));
        return Ok(answer);
    }
    shop.write(&format!("Give back {name}"), state, &state.packages, &lock)?;
    shop.save()?;
    let gone: PathBuf = files::beside(&dir);
    fs::rename(&dir, &gone).with_context(|| format!("{} is in use, close the program that has it open", told(&dir)))?;
    fs::remove_dir_all(&gone).with_context(|| format!("{} is left over, delete it", told(&gone)))?;
    Ok(answer)
}
fn published(shop: &Shop, state: &State, packs: &Packages, p: &Package, sum: &Sum) -> Result<(Locked, Vec<String>)> {
    let (name, version) = (&p.info.name, p.info.version);
    let from = match state.packages.get(name) {
        Some(Asked::Git { address, at }) => return Ok((shop.source.from_git(name, address, at)?.1, vec![])),
        Some(Asked::Folder(path)) => bail!("game.toml names the folder {path} for {name}, there is no published one"),
        Some(Asked::Listed { from: Some(list), .. }) => Origin::Registry(list.clone()),
        Some(Asked::Listed { from: None, .. }) => Origin::Skald,
        None => {
            let by = packs.list.iter().filter(|q| q.info.needs.contains_key(name)).filter_map(|q| q.locked.as_ref());
            by.map(|l| l.from.clone()).find(|from| list_of(from).is_some()).unwrap_or(Origin::Skald)
        }
    };
    let list = list_of(&from).unwrap_or(SKALD);
    let Got { index, warnings } = shop.source.list(list)?;
    let there = index.get(name).and_then(|l| l.versions.iter().find(|v| v.version == version));
    let there =
        there.with_context(|| format!("{} does not have {name} {version}, so it cannot go back", place(list)))?;
    let locked = Locked {
        name: name.clone(),
        version,
        tag: None,
        commit: None,
        sum: Some(there.sum.clone()),
        from: from.clone(),
    };
    if there.sum == *sum {
        shop.source.from_list(list, &locked, &there.archive)?;
    }
    Ok((locked, warnings))
}
