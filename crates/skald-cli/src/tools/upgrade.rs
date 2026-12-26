use super::package;
use crate::crash;
use anyhow::Result;
use serde_json::{Value, json};
use skald_core::{
    effects::Library,
    files::{RELEASE as ENGINE, Workspace},
    script::all_std,
};
use skald_packages::lacks::{Thing, lacks};
use skald_upgrade::{Back, Look, Plan, Start, files, plan, recover, write};
use std::{
    cell::RefCell,
    path::{Path, PathBuf},
    time::{SystemTime, UNIX_EPOCH},
};

const BACK: &str = "An earlier upgrade had not finished. It was taken back first";
const SAVES: &str = "Games that players saved before this upgrade still load, but what was a part starts anew in them: \
                     doors stand as in the scene, health is full";

mod loads;
mod undo;

#[derive(clap::Args, Default)]
pub struct Opts {
    #[arg(long, help = "Only say what would change, write nothing")]
    dry: bool,
    #[arg(long, help = "Also turn scenes, prefabs and scripts into objects, the new form of a game")]
    objects: bool,
    #[arg(long, help = "Also add the packages that have what the game uses and the engine no longer brings")]
    packages: bool,
    #[arg(long, conflicts_with_all = ["objects", "packages"], help = "Take the last upgrade back")]
    undo: bool,
}

pub fn hint(root: &Workspace, game: &str) -> Option<String> {
    skald_upgrade::hint(&root.game(game)).map(|told| format!("Hint: {told}"))
}
pub fn all(root: &Workspace, game: &str, o: &Opts) -> Result<Value> {
    if o.undo {
        return run(root, game, o);
    }
    let dir = root.game(game);
    let back = if o.dry { None } else { recover(&dir)? };
    let (mut missing, mut added, mut start) = (missing(&dir), vec![], None);
    if !missing.is_empty() && !o.dry && (o.packages || wants(&missing)?) {
        start = Some(Start::of(&dir));
        package::add_to(root, game, &missing)?;
        added = std::mem::take(&mut missing);
    }
    let mut value = match (from(root, game, o, start.as_ref()), start) {
        (Err(e), Some(start)) => {
            start.put_back(&dir)?;
            return Err(e);
        }
        (done, _) => done?,
    };
    if let Some(back) = back {
        value["note"] = json!(taken_back(BACK, &back));
    }
    if !added.is_empty() {
        value["added"] = json!(added);
    }
    if !missing.is_empty() {
        value["to_add"] = json!(format!("skald package add {}", missing.join(" ")));
        value["missing"] = json!(missing);
    }
    Ok(value)
}
pub(super) fn missing(game: &Path) -> Vec<String> {
    let effects = Library::plain();
    let has = |thing, name: &str| match thing {
        Thing::Module => all_std().any(|(module, _)| *module == name),
        Thing::Effect => effects.find(name).is_some(),
    };
    lacks(game, has).into_iter().collect()
}
fn wants(missing: &[String]) -> Result<bool> {
    let (are, them) = if missing.len() == 1 { ("is a package", "it") } else { ("are packages", "them") };
    let question = format!("This game uses {}, which {are} now. Add {them}?", missing.join(" and "));
    Ok(package::is_asked() && package::says_yes(&question)?)
}
pub fn run(root: &Workspace, game: &str, o: &Opts) -> Result<Value> {
    from(root, game, o, None)
}
fn from(root: &Workspace, game: &str, o: &Opts, start: Option<&Start>) -> Result<Value> {
    let dir = root.game(game);
    if o.undo {
        return undo::undo(root, &dir, o.dry);
    }
    if o.dry {
        let plan = plan(&files(&dir)?, ENGINE, o.objects)?;
        let look_at = loads::scripts(&plan)?;
        let mut more = json!({ "dry": true });
        if o.objects && has_parts(&plan) {
            more["saved_games"] = json!(SAVES);
        }
        return Ok(answer(&plan, look_at, more));
    }
    let back = recover(&dir)?;
    let mut plan = plan(&files(&dir)?, ENGINE, o.objects)?;
    let whole = plan.changes.iter().any(|c| c.new != "game.toml");
    let look_at = RefCell::new(loads::scripts(&plan)?);
    let before = if whole { loads::prefabs(root, game) } else { Default::default() };
    let keep = keep(root, &dir);
    let check = || -> Result<()> {
        look_at.borrow_mut().extend(loads::loads(root, game, whole, &before)?);
        Ok(())
    };
    let mut more = json!({});
    if o.objects && has_parts(&plan) {
        log::warn!("{SAVES}");
        more["saved_games"] = json!(SAVES);
    }
    if let Some(start) = start {
        start.enter(&dir, &mut plan);
    }
    write(&dir, &keep, &plan, &check, &|_| Ok(()))?;
    if !plan.changes.is_empty() {
        more["old_files"] = json!(keep);
    }
    if let Some(back) = back {
        more["note"] = json!(taken_back(BACK, &back));
    }
    Ok(answer(&plan, look_at.into_inner(), more))
}
fn has_parts(plan: &Plan) -> bool {
    plan.changes.iter().any(|c| String::from_utf8_lossy(&c.before).contains("parts"))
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
