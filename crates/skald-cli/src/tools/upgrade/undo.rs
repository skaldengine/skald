use super::{prefix, taken_back};
use anyhow::{Context, Result};
use serde_json::{Value, json};
use skald_core::files::Workspace;
use skald_upgrade::{last, recover, unfinished};
use std::path::{Path, PathBuf};

pub fn undo(root: &Workspace, dir: &Path, dry: bool) -> Result<Value> {
    if unfinished(dir) {
        if dry {
            return Ok(json!({ "dry": true, "note": "An upgrade had not finished. Its old files come back" }));
        }
        let back = recover(dir)?.context("the unfinished upgrade is gone, run the command again")?;
        return Ok(json!({ "taken_back": back.files, "note": taken_back("The upgrade had not finished", &back) }));
    }
    let taken = last(dir, &keeps(root, dir))?
        .context("There is no upgrade of this game to take back: cache/upgrade/ has no list of one")?;
    let names: Vec<&String> = taken.plan.changes.iter().map(|c| &c.new).chain(&taken.gone).collect();
    let mut answer = json!({ "taken_back": names });
    if dry {
        answer["dry"] = json!(true);
        return Ok(answer);
    }
    taken.write(dir, &|_| Ok(()))?;
    answer["new_files"] = json!(taken.new_files());
    Ok(answer)
}
fn keeps(root: &Workspace, dir: &Path) -> Vec<PathBuf> {
    let start = prefix(root, dir);
    let dated = |name: &str| {
        let day = name.strip_prefix(&start).and_then(|rest| rest.get(..10));
        day.is_some_and(|d| {
            d.bytes().enumerate().all(|(i, c)| if i == 4 || i == 7 { c == b'-' } else { c.is_ascii_digit() })
        })
    };
    let all = std::fs::read_dir(root.join("cache/upgrade")).into_iter().flatten().flatten();
    let mut all: Vec<PathBuf> = all.filter(|f| dated(&f.file_name().to_string_lossy())).map(|f| f.path()).collect();
    all.sort_by(|a, b| b.cmp(a));
    all
}
