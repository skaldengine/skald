use crate::{
    disk::{Journal, RECORD, Step, put, remove, write},
    plan::{Change, Plan},
};
use anyhow::{Context, Result, ensure};
use std::{
    fs,
    path::{Path, PathBuf},
};

const MOST: usize = 5;

pub struct Taken {
    pub keep: PathBuf,
    pub plan: Plan,
    pub gone: Vec<String>,
}

pub fn last(game: &Path, keeps: &[PathBuf]) -> Result<Option<Taken>> {
    for keep in keeps {
        let Ok(text) = fs::read_to_string(keep.join(RECORD)) else { continue };
        let list: Journal =
            serde_json::from_str(&text).with_context(|| format!("{} cannot be read", keep.join(RECORD).display()))?;
        let own = |path: &Path| fs::canonicalize(path).ok();
        if own(&game.join(&list.keep)) != own(keep) {
            continue;
        }
        let (mut changes, mut changed, mut back) = (vec![], vec![], true);
        let mut gone = vec![];
        for s in &list.swaps {
            if s.fresh {
                let now = fs::read(game.join(&s.new)).ok();
                back &= now.is_none();
                match now {
                    Some(now) if s.made(&now) => gone.push(s.new.clone()),
                    Some(_) => changed.push(s.new.as_str()),
                    None => {}
                }
                continue;
            }
            let kept = keep.join(&s.old);
            let after = fs::read(&kept).with_context(|| format!("{} cannot be read", kept.display()))?;
            let (old, new) = (fs::read(game.join(&s.old)).ok(), fs::read(game.join(&s.new)).ok());
            let moved = s.old != s.new;
            back &= old.as_ref() == Some(&after) && !(moved && new.is_some());
            if moved && old.is_some() {
                changed.push(s.old.as_str());
            }
            match new.filter(|now| s.made(now)) {
                Some(before) => changes.push(Change { old: s.new.clone(), new: s.old.clone(), before, after }),
                None => changed.push(s.new.as_str()),
            }
        }
        if back {
            continue;
        }
        let more = changed.len().saturating_sub(MOST);
        let more = if more > 0 { format!(" and {more} more") } else { String::new() };
        ensure!(
            changed.is_empty(),
            "Changed since the upgrade: {}{more}. Taking the upgrade back would lose that work, so nothing was \
             changed. The files as they were before it are in {}",
            changed[..changed.len().min(MOST)].join(", "),
            keep.display()
        );
        return Ok(Some(Taken { keep: keep.clone(), gone, plan: Plan { changes, ..Default::default() } }));
    }
    Ok(None)
}
impl Taken {
    pub fn new_files(&self) -> PathBuf {
        self.keep.join("taken_back")
    }
    pub fn write(&self, game: &Path, step: Step) -> Result<()> {
        let read = |file: &String| -> Result<_> {
            let bytes = fs::read(game.join(file))?;
            Ok((game.join(file), self.new_files().join(file), bytes))
        };
        let gone = self.gone.iter().map(read).collect::<Result<Vec<_>>>()?;
        for (file, kept, bytes) in &gone {
            put(kept, bytes)?;
            remove(file)?;
        }
        if let Err(e) = write(game, &self.new_files(), &self.plan, &|| Ok(()), step) {
            gone.iter().try_for_each(|(file, _, bytes)| put(file, bytes))?;
            return Err(e);
        }
        fs::rename(self.keep.join(RECORD), self.new_files().join("of_the_upgrade.json")).ok();
        Ok(())
    }
}
