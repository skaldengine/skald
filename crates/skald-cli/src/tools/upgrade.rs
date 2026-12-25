use crate::crash;
use anyhow::{Context, Result};
use serde_json::{Value, json};
use skald_core::{assets::Folder, files::Workspace, scene::SceneDesc};
use skald_upgrade::{OBJECTS, Plan, files, plan, recover, write};
use std::time::{SystemTime, UNIX_EPOCH};

const ENGINE: &str = env!("CARGO_PKG_VERSION");

#[derive(clap::Args)]
pub struct Opts {
    /// Only say what would change, write nothing
    #[arg(long)]
    dry: bool,
}

pub fn run(root: &Workspace, game: &str, o: &Opts) -> Result<Value> {
    let dir = root.game(game);
    if o.dry {
        return Ok(answer(&plan(&files(&dir)?, ENGINE, OBJECTS)?, json!({ "dry": true })));
    }
    let back = recover(&dir)?;
    let plan = plan(&files(&dir)?, ENGINE, OBJECTS)?;
    let now = SystemTime::now().duration_since(UNIX_EPOCH).map_or(0, |d| d.as_secs());
    let name = dir.file_name().filter(|_| !root.is_single()).map(|n| format!("{}_", n.to_string_lossy()));
    let keep = root.join("cache/upgrade").join(name.unwrap_or_default() + &crash::name(now));
    let whole = plan.changes.iter().any(|c| c.new != "game.toml");
    write(&dir, &keep, &plan, &|| loads(root, game, whole), &|_| Ok(()))?;
    let mut more = json!({});
    if !plan.changes.is_empty() {
        more["old_files"] = json!(keep);
    }
    if back {
        more["note"] = json!("An earlier upgrade had not finished. It was taken back first");
    }
    Ok(answer(&plan, more))
}
fn loads(root: &Workspace, game: &str, scenes: bool) -> Result<()> {
    let told = "The upgraded game does not load, so the old files are back";
    let folder = Folder::open(root, game).context(told)?;
    let all = if scenes { folder.list("scenes", "toml") } else { vec![] };
    all.iter().try_for_each(|s| SceneDesc::load(&folder, s).map(drop).with_context(|| format!("{told}: scene {s}")))
}
fn answer(plan: &Plan, mut more: Value) -> Value {
    more["changed"] = plan.changes.iter().map(|c| c.new.as_str()).collect();
    more["look_at"] = json!(plan.look_at);
    more
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn an_old_game_gets_the_version_once_and_still_loads() {
        let dir = std::env::temp_dir().join(format!("skald-cli-upgrade-{}", std::process::id()));
        std::fs::remove_dir_all(&dir).ok();
        std::fs::create_dir_all(dir.join("scenes")).unwrap();
        let head = "title = \"T\"\nstart = \"start\"\n";
        std::fs::write(dir.join("game.toml"), head).unwrap();
        std::fs::write(dir.join("scenes/start.toml"), "[[entity]]\nname = \"a\"\nmodel = \"a\"\n").unwrap();
        let (root, game) = Workspace::of(&dir, &dir);
        let text = || std::fs::read_to_string(dir.join("game.toml")).unwrap();
        let dry = run(&root, &game, &Opts { dry: true }).unwrap();
        assert_eq!(dry["changed"], json!(["scenes/start.toml", "game.toml"]));
        assert_eq!(text(), head);
        let told = run(&root, &game, &Opts { dry: false }).unwrap();
        assert_eq!(text(), format!("engine = \"{ENGINE}\"\nformat = 2\n{head}"));
        let scene = std::fs::read_to_string(dir.join("scenes/start.toml")).unwrap();
        assert_eq!(scene, "[[object]]\nname = \"a\"\nmodel = \"a\"\n");
        let kept = std::path::PathBuf::from(told["old_files"].as_str().unwrap());
        assert_eq!(std::fs::read_to_string(kept.join("game.toml")).unwrap(), head);
        assert_eq!(run(&root, &game, &Opts { dry: false }).unwrap(), json!({ "changed": [], "look_at": [] }));
        Folder::open(&root, &game).unwrap();
        std::fs::remove_dir_all(dir).ok();
    }
}
