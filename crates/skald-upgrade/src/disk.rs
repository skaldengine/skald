use crate::plan::{Change, Plan};
use anyhow::{Context, Result, ensure};
use serde::{Deserialize, Serialize};
use serde_json::Value;
use skald_files::{hash, replace};
use std::{
    fs,
    io::Write,
    path::{Component, Path, PathBuf},
};

const STAGE: &str = ".upgrade";
const JOURNAL: &str = "journal.json";
pub(crate) const RECORD: &str = "upgrade.json";

#[derive(Serialize, Deserialize)]
pub(crate) struct Journal {
    pub keep: PathBuf,
    pub swaps: Vec<Swap>,
}
#[derive(Serialize, Deserialize)]
pub(crate) struct Swap {
    pub old: String,
    pub new: String,
    after: Value,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    found: Option<Value>,
    #[serde(default)]
    pub fresh: bool,
}
impl Swap {
    pub fn made(&self, now: &[u8]) -> bool {
        self.after == hash(now)
    }
    fn ours(&self, now: &[u8]) -> bool {
        self.made(now) || self.found.as_ref().is_some_and(|found| *found == hash(now))
    }
}
#[derive(Debug, PartialEq)]
pub struct Back {
    pub files: Vec<String>,
    pub changed: Option<PathBuf>,
}

pub type Step<'a> = &'a dyn Fn(&str) -> Result<()>;

pub fn write(game: &Path, keep: &Path, plan: &Plan, check: &dyn Fn() -> Result<()>, step: Step) -> Result<()> {
    recover(game)?;
    if plan.changes.is_empty() {
        return Ok(());
    }
    let stage = game.join(STAGE);
    let done = prepare(game, keep, plan, step).and_then(|journal| {
        let list = serde_json::to_vec_pretty(&journal)?;
        let swapped = put(&keep.join(RECORD), &list)
            .and_then(|()| swap(game, &journal, step))
            .and_then(|()| check())
            .and_then(|()| step("checked"));
        if let Err(e) = swapped {
            undo(game, &journal).with_context(|| format!("the old files are in {}", keep.display()))?;
            fs::remove_file(stage.join(JOURNAL)).ok();
            return Err(e);
        }
        fs::remove_file(stage.join(JOURNAL)).context("the upgrade could not be finished")
    });
    if !stage.join(JOURNAL).exists() {
        fs::remove_dir_all(&stage).ok();
    }
    done
}

pub fn unfinished(game: &Path) -> bool {
    game.join(STAGE).join(JOURNAL).exists()
}
pub fn recover(game: &Path) -> Result<Option<Back>> {
    let stage = game.join(STAGE);
    let Ok(text) = fs::read_to_string(stage.join(JOURNAL)) else {
        fs::remove_dir_all(&stage).ok();
        return Ok(None);
    };
    let journal: Journal = serde_json::from_str(&text).context("the list of an unfinished upgrade cannot be read")?;
    let changed = undo(game, &journal).context("an unfinished upgrade cannot be taken back")?;
    fs::remove_file(stage.join(JOURNAL))?;
    fs::remove_dir_all(&stage).ok();
    Ok(Some(Back { files: journal.swaps.into_iter().map(|s| s.old).collect(), changed }))
}

fn prepare(game: &Path, keep: &Path, plan: &Plan, step: Step) -> Result<Journal> {
    let stage = game.join(STAGE);
    for c in &plan.changes {
        if let Some(first) = plan.at_first(c) {
            put(&keep.join(&c.old), first)?;
            put(&stage.join("old").join(&c.old), first)?;
        }
        step(&format!("kept {}", c.old))?;
        put(&stage.join("new").join(&c.new), &c.after)?;
        step(&format!("staged {}", c.new))?;
    }
    for c in &plan.changes {
        let same = fs::read(game.join(&c.old)).is_ok_and(|now| now == c.before);
        ensure!(same, "{} was changed while the upgrade was running. Nothing was changed, run it again", c.old);
        let free = c.old == c.new || !game.join(&c.new).exists();
        ensure!(free, "{} exists already. Nothing was changed, rename it and run the upgrade again", c.new);
    }
    let last = |c: &&Change| c.old == "game.toml";
    let order = plan.changes.iter().filter(|c| !last(c)).chain(plan.changes.iter().filter(last));
    let one = |c: &Change| Swap {
        old: c.old.clone(),
        new: c.new.clone(),
        after: hash(&c.after).into(),
        found: plan.first.contains_key(&c.old).then(|| hash(&c.before).into()),
        fresh: plan.at_first(c).is_none(),
    };
    let swaps = order.map(one).collect();
    let journal = Journal { keep: way(&std::path::absolute(game)?, &std::path::absolute(keep)?), swaps };
    let draft = stage.join("journal.new");
    put(&draft, &serde_json::to_vec_pretty(&journal)?)?;
    step("listed")?;
    replace(&draft, &stage.join(JOURNAL))?;
    Ok(journal)
}
fn swap(game: &Path, journal: &Journal, step: Step) -> Result<()> {
    step("begun")?;
    for s in &journal.swaps {
        let to = game.join(&s.new);
        folder(&to)?;
        let from = game.join(STAGE).join("new").join(&s.new);
        replace(&from, &to).with_context(|| format!("{} cannot be written", to.display()))?;
        step(&format!("swapped {}", s.new))?;
        if s.old != s.new {
            remove(&game.join(&s.old))?;
            step(&format!("removed {}", s.old))?;
        }
    }
    Ok(())
}
fn undo(game: &Path, journal: &Journal) -> Result<Option<PathBuf>> {
    let keep = game.join(&journal.keep);
    let kept = |s: &Swap| {
        if s.fresh {
            return Ok(None);
        }
        let all = [game.join(STAGE).join("old").join(&s.old), keep.join(&s.old)];
        let found = all.iter().find_map(|file| fs::read(file).ok());
        found.map(Some).with_context(|| format!("{} is missing", all[0].display()))
    };
    let old: Vec<Option<Vec<u8>>> = journal.swaps.iter().map(kept).collect::<Result<_>>()?;
    fs::remove_file(keep.join(RECORD)).ok();
    let spare = if keep.is_dir() { keep } else { game.join("cache/upgrade") }.join("changed_since");
    let mut changed = false;
    for (s, before) in journal.swaps.iter().zip(&old) {
        for file in [&s.old, &s.new] {
            let Ok(now) = fs::read(game.join(file)) else { continue };
            if before.as_ref() != Some(&now) && !s.ours(&now) {
                put(&spare.join(file), &now)?;
                changed = true;
            }
        }
        let (old, back) = (game.join(&s.old), game.join(STAGE).join("back"));
        let now = fs::read(&old).ok();
        if let Some(before) = before.as_ref().filter(|before| now.as_ref() != Some(*before)) {
            put(&back, before)?;
            folder(&old)?;
            replace(&back, &old).with_context(|| format!("{} cannot be put back", old.display()))?;
        }
        let new = game.join(&s.new);
        if (s.fresh || s.old != s.new) && new.exists() {
            remove(&new)?;
        }
    }
    Ok(changed.then_some(spare))
}

fn way(from: &Path, to: &Path) -> PathBuf {
    let (a, b): (Vec<Component>, Vec<Component>) = (from.components().collect(), to.components().collect());
    let same = a.iter().zip(&b).take_while(|(a, b)| a == b).count();
    if same == 0 {
        return to.into();
    }
    a[same..].iter().map(|_| Component::ParentDir).chain(b[same..].iter().copied()).collect()
}
pub(crate) fn remove(file: &Path) -> Result<()> {
    fs::remove_file(file).with_context(|| format!("{} cannot be removed", file.display()))?;
    if let Some(dir) = file.parent() {
        fs::remove_dir(dir).ok();
    }
    Ok(())
}
fn folder(file: &Path) -> Result<()> {
    let dir = file.parent().context("a file needs a folder")?;
    fs::create_dir_all(dir).with_context(|| format!("{} cannot be created", dir.display()))
}
pub(crate) fn put(file: &Path, bytes: &[u8]) -> Result<()> {
    folder(file)?;
    let write = || -> std::io::Result<()> {
        let mut f = fs::File::create(file)?;
        f.write_all(bytes)?;
        f.sync_all()
    };
    write().with_context(|| format!("{} cannot be written", file.display()))
}

#[cfg(test)]
mod tests {
    use super::way;
    use std::path::Path;

    #[test]
    fn the_way_to_the_old_files_goes_through_the_common_folder() {
        let game = Path::new("/work/games/hall");
        assert_eq!(way(game, Path::new("/work/cache/upgrade/x")), Path::new("../../cache/upgrade/x"));
        assert_eq!(way(game, Path::new("/work/games/hall/cache/x")), Path::new("cache/x"));
    }
}
