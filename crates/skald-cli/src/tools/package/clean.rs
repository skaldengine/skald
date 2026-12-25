use super::shop::Shop;
use anyhow::{Context, Result, bail};
use skald_core::files::{self, is_game};
use skald_edit::{
    actions::{Answer, Args},
    json,
};
use skald_packages::{Lock, Version, lock, valid_name};
use std::{
    collections::BTreeSet,
    fs,
    path::{Path, PathBuf},
};

pub fn clean(shop: &mut Shop, args: &Args) -> Result<Answer> {
    let mut games: BTreeSet<PathBuf> = shop.root.games().iter().map(|g| shop.root.game(g)).collect();
    games.extend(shop.recent.iter().cloned());
    let (here, away): (Vec<PathBuf>, Vec<PathBuf>) = games.into_iter().partition(|g| is_game(g));
    let mut used = BTreeSet::new();
    for game in &here {
        used.extend(folders(game)?);
    }
    let all = kept(&shop.store);
    let (keep, unused): (Vec<String>, Vec<String>) = all.into_iter().partition(|f| used.contains(f));
    let bytes = |f: &String| files::walk(shop.store.join(f)).iter().filter_map(|p| files::size(p).ok()).sum::<u64>();
    let told: Vec<_> = unused.iter().map(|f| json!({"folder": f, "bytes": bytes(f)})).collect();
    let mut answer = Answer::with("unused", json!(told));
    answer.more.insert("kept".into(), json!(keep.len()));
    answer.more.insert("games".into(), json!(here.len()));
    answer.more.insert("store".into(), json!(super::add::told(&shop.store)));
    if !args.yes("apply") {
        if !unused.is_empty() {
            answer.more.insert("delete".into(), json!("skald package clean --apply"));
        }
        let gone = away.iter().map(|g| format!("{} is not there, what only it uses counts as unused", g.display()));
        answer.warnings = gone.collect();
        return Ok(answer);
    }
    let mut deleted = vec![];
    for folder in &unused {
        match delete(&shop.store, folder) {
            Ok(()) => deleted.push(folder),
            Err(e) => answer.warnings.push(format!("{folder} stays: {e:#}")),
        }
    }
    answer.more.insert("deleted".into(), json!(deleted));
    Ok(answer)
}
fn folders(game: &Path) -> Result<Vec<String>> {
    let file = game.join(lock::FILE);
    if !file.exists() {
        return Ok(vec![]);
    }
    let read = || Lock::parse(&fs::read_to_string(&file)?);
    let lock = read().with_context(|| {
        format!("{} cannot be read, so nobody knows what this game uses. Nothing was deleted", file.display())
    })?;
    Ok(lock.package.iter().filter_map(|l| l.folder()).collect())
}
fn kept(store: &Path) -> Vec<String> {
    let all = fs::read_dir(store).into_iter().flatten().flatten().filter(|e| e.path().is_dir());
    let mut all: Vec<String> = all.filter_map(|e| e.file_name().into_string().ok()).filter(|f| is_ours(f)).collect();
    all.sort();
    all
}
fn is_ours(folder: &str) -> bool {
    let parts: Vec<&str> = folder.split('-').collect();
    let [name, version, sum] = parts[..] else { return false };
    valid_name(name) && Version::of(version).is_some() && sum.len() == 8 && sum.bytes().all(|b| b.is_ascii_hexdigit())
}
fn delete(store: &Path, folder: &str) -> Result<()> {
    let away = store.join(".work").join(format!("{folder}.gone"));
    fs::create_dir_all(store.join(".work"))?;
    if away.exists() {
        fs::remove_dir_all(&away)?;
    }
    if let Err(e) = fs::rename(store.join(folder), &away) {
        bail!("another program uses it ({e})");
    }
    fs::remove_file(store.join(".sums").join(folder)).ok();
    fs::remove_dir_all(&away).with_context(|| format!("{} is left over", away.display()))
}
