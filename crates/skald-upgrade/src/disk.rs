use crate::plan::{Change, Plan};
use anyhow::{Context, Result, ensure};
use serde::{Deserialize, Serialize};
use skald_files::replace;
use std::{
    fs,
    hash::{DefaultHasher, Hash, Hasher},
    io::Write,
    path::{Path, PathBuf},
};

const STAGE: &str = ".upgrade";
const JOURNAL: &str = "journal.json";

#[derive(Serialize, Deserialize)]
struct Journal {
    keep: PathBuf,
    swaps: Vec<Swap>,
}
#[derive(Serialize, Deserialize)]
struct Swap {
    old: String,
    new: String,
    after: u64,
}

pub type Step<'a> = &'a dyn Fn(&str) -> Result<()>;

pub fn write(game: &Path, keep: &Path, plan: &Plan, check: &dyn Fn() -> Result<()>, step: Step) -> Result<()> {
    recover(game)?;
    if plan.changes.is_empty() {
        return Ok(());
    }
    let stage = game.join(STAGE);
    let done = prepare(game, keep, plan, step).and_then(|journal| {
        let swapped = swap(game, &journal, step).and_then(|()| check()).and_then(|()| step("checked"));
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
pub fn recover(game: &Path) -> Result<bool> {
    let stage = game.join(STAGE);
    let Ok(text) = fs::read_to_string(stage.join(JOURNAL)) else {
        fs::remove_dir_all(&stage).ok();
        return Ok(false);
    };
    let journal: Journal = serde_json::from_str(&text).context("the list of an unfinished upgrade cannot be read")?;
    undo(game, &journal)
        .with_context(|| format!("an unfinished upgrade: the old files are in {}", journal.keep.display()))?;
    fs::remove_file(stage.join(JOURNAL))?;
    fs::remove_dir_all(&stage).ok();
    Ok(true)
}

fn prepare(game: &Path, keep: &Path, plan: &Plan, step: Step) -> Result<Journal> {
    let stage = game.join(STAGE);
    for c in &plan.changes {
        put(&keep.join(&c.old), &c.before)?;
        step(&format!("kept {}", c.old))?;
        put(&stage.join(&c.new), &c.after)?;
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
    let swaps = order.map(|c| Swap { old: c.old.clone(), new: c.new.clone(), after: mark(&c.after) }).collect();
    let journal = Journal { keep: std::path::absolute(keep)?, swaps };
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
        replace(&game.join(STAGE).join(&s.new), &to).with_context(|| format!("{} cannot be written", to.display()))?;
        step(&format!("swapped {}", s.new))?;
        if s.old != s.new {
            fs::remove_file(game.join(&s.old)).with_context(|| format!("{} cannot be removed", s.old))?;
            step(&format!("removed {}", s.old))?;
        }
    }
    Ok(())
}
fn undo(game: &Path, journal: &Journal) -> Result<()> {
    for s in &journal.swaps {
        let kept = journal.keep.join(&s.old);
        let before = fs::read(&kept).with_context(|| format!("{} is missing", kept.display()))?;
        for file in [&s.old, &s.new] {
            let Ok(now) = fs::read(game.join(file)) else { continue };
            if now != before && mark(&now) != s.after {
                put(&journal.keep.join("changed_since").join(file), &now)?;
            }
        }
        let (old, back) = (game.join(&s.old), game.join(STAGE).join("back"));
        if fs::read(&old).ok().as_ref() != Some(&before) {
            put(&back, &before)?;
            folder(&old)?;
            replace(&back, &old).with_context(|| format!("{} cannot be put back", old.display()))?;
        }
        let new = game.join(&s.new);
        if s.old != s.new && new.exists() {
            fs::remove_file(&new)?;
            if let Some(dir) = new.parent() {
                fs::remove_dir(dir).ok();
            }
        }
    }
    Ok(())
}

fn mark(bytes: &[u8]) -> u64 {
    let mut hasher = DefaultHasher::new();
    bytes.hash(&mut hasher);
    hasher.finish()
}
fn folder(file: &Path) -> Result<()> {
    let dir = file.parent().context("a file needs a folder")?;
    fs::create_dir_all(dir).with_context(|| format!("{} cannot be created", dir.display()))
}
fn put(file: &Path, bytes: &[u8]) -> Result<()> {
    folder(file)?;
    let write = || -> std::io::Result<()> {
        let mut f = fs::File::create(file)?;
        f.write_all(bytes)?;
        f.sync_all()
    };
    write().with_context(|| format!("{} cannot be written", file.display()))
}
