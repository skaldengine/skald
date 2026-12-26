use crate::crash;
use anyhow::Result;
use serde_json::{Value, json};
use skald_core::files::{RELEASE as ENGINE, Workspace};
use skald_upgrade::{Back, Look, Plan, files, plan, recover, speaks_old, write};
use std::{
    cell::RefCell,
    path::{Path, PathBuf},
    time::{SystemTime, UNIX_EPOCH},
};

mod loads;
mod undo;

#[derive(clap::Args, Default)]
pub struct Opts {
    #[arg(long, help = "Only say what would change, write nothing")]
    dry: bool,
    #[arg(long, help = "Also turn scenes, prefabs and scripts into objects, the new form of a game")]
    objects: bool,
    #[arg(long, conflicts_with = "objects", help = "Take the last upgrade back, if nothing was changed since")]
    undo: bool,
}

pub fn hint(root: &Workspace, game: &str) -> Option<String> {
    if skald_upgrade::unfinished(&root.game(game)) {
        return Some(
            "Hint: an upgrade of this game was interrupted, so only some of its files are new: \
             run skald upgrade --undo, it puts the old files back"
                .into(),
        );
    }
    speaks_old(&root.game(game)).unwrap_or(false).then(|| {
        "Hint: this game still uses names from before Skald 0.3.0, which mean nothing any more: run skald upgrade"
            .into()
    })
}
pub fn run(root: &Workspace, game: &str, o: &Opts) -> Result<Value> {
    let dir = root.game(game);
    if o.undo {
        return undo::undo(root, &dir, o.dry);
    }
    if o.dry {
        let plan = plan(&files(&dir)?, ENGINE, o.objects)?;
        let look_at = loads::scripts(&plan)?;
        return Ok(answer(&plan, look_at, json!({ "dry": true })));
    }
    let back = recover(&dir)?;
    let plan = plan(&files(&dir)?, ENGINE, o.objects)?;
    let whole = plan.changes.iter().any(|c| c.new != "game.toml");
    let look_at = RefCell::new(loads::scripts(&plan)?);
    let before = if whole { loads::prefabs(root, game) } else { Default::default() };
    let keep = keep(root, &dir);
    let check = || -> Result<()> {
        look_at.borrow_mut().extend(loads::loads(root, game, whole, &before)?);
        Ok(())
    };
    write(&dir, &keep, &plan, &check, &|_| Ok(()))?;
    let mut more = json!({});
    if !plan.changes.is_empty() {
        more["old_files"] = json!(keep);
    }
    if let Some(back) = back {
        let first = "An earlier upgrade had not finished. It was taken back first";
        more["note"] = json!(taken_back(first, &back));
    }
    Ok(answer(&plan, look_at.into_inner(), more))
}
fn taken_back(note: &str, back: &Back) -> String {
    match &back.changed {
        Some(at) => format!("{note}. What was changed in between is in {}", at.display()),
        None => note.into(),
    }
}
fn prefix(root: &Workspace, dir: &Path) -> String {
    let name = dir.file_name().filter(|_| !root.is_single()).map(|n| format!("{}_", n.to_string_lossy()));
    name.unwrap_or_default()
}
fn keep(root: &Workspace, dir: &Path) -> PathBuf {
    let now = SystemTime::now().duration_since(UNIX_EPOCH).map_or(0, |d| d.as_secs());
    let first = root.join("cache/upgrade").join(prefix(root, dir) + &crash::name(now));
    let more = (2..).map(|n| PathBuf::from(format!("{}_{n}", first.display())));
    std::iter::once(first.clone()).chain(more).find(|k| !k.exists()).unwrap_or(first)
}
fn answer(plan: &Plan, look_at: Vec<Look>, mut more: Value) -> Value {
    more["changed"] = plan.changes.iter().map(|c| c.new.as_str()).collect();
    more["look_at"] = json!([&plan.look_at[..], &look_at[..]].concat());
    more
}

#[cfg(test)]
mod old_words;

#[cfg(test)]
mod tests;
