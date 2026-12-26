use crate::plan::{Change, Plan};
use anyhow::{Context, Result};
use skald_packages::lock;
use std::{collections::BTreeMap, fs, path::Path};

const FILES: [&str; 2] = ["game.toml", lock::FILE];

pub struct Start(BTreeMap<&'static str, Option<Vec<u8>>>);

impl Start {
    pub fn of(game: &Path) -> Self {
        Self(FILES.map(|file| (file, fs::read(game.join(file)).ok())).into())
    }
    pub fn enter(&self, game: &Path, plan: &mut Plan) {
        for (file, first) in &self.0 {
            let now = fs::read(game.join(file)).ok().filter(|now| first.as_ref() != Some(now));
            let Some(now) = now else { continue };
            if plan.changes.iter().all(|c| c.old != *file) {
                let name = file.to_string();
                plan.changes.push(Change { old: name.clone(), new: name, before: now.clone(), after: now });
            }
            plan.first.insert(file.to_string(), first.clone());
        }
    }
    pub fn put_back(&self, game: &Path) -> Result<()> {
        for (file, first) in &self.0 {
            let path = game.join(file);
            if fs::read(&path).ok() == *first {
                continue;
            }
            let done = first.as_ref().map_or_else(|| fs::remove_file(&path), |bytes| fs::write(&path, bytes));
            done.with_context(|| format!("{file} cannot be put back"))?;
        }
        Ok(())
    }
}
