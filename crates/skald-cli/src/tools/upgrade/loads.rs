use anyhow::{Context, Result, anyhow, ensure};
use skald_core::{
    assets::Folder,
    files::Workspace,
    scene::SceneDesc,
    script::{gather, syntax},
};
use skald_upgrade::{Look, Plan};
use std::collections::BTreeMap;

const TOLD: &str = "The upgraded game does not load, so the old files are back";
const OLD: &str = "this file had this mistake before the upgrade as well";

pub type Broken = BTreeMap<String, String>;

fn look(file: impl Into<String>, why: impl Into<String>) -> Look {
    Look { file: file.into(), line: 1, why: why.into() }
}
pub fn scripts(plan: &Plan) -> Result<Vec<Look>> {
    let mut all = vec![];
    for c in plan.changes.iter().filter(|c| c.new.ends_with(".luau")) {
        let Err(e) = syntax(&c.new, &String::from_utf8_lossy(&c.after)) else { continue };
        ensure!(
            syntax(&c.old, &String::from_utf8_lossy(&c.before)).is_err(),
            "The upgrade of {} went wrong, nothing was changed. Please report this with the file: {e:#}",
            c.old
        );
        all.push(look(&c.new, format!("{OLD}: {e:#}")));
    }
    Ok(all)
}
pub fn prefabs(root: &Workspace, game: &str) -> Broken {
    Folder::open(root, game).map(|folder| broken(&folder)).unwrap_or_default()
}
fn broken(folder: &Folder) -> Broken {
    let all = folder.list("prefabs", "toml").into_iter();
    all.filter_map(|p| SceneDesc::prefab(folder, &p).err().map(|e| (p, format!("{e:#}")))).collect()
}
pub fn loads(root: &Workspace, game: &str, whole: bool, before: &Broken) -> Result<Vec<Look>> {
    let folder = Folder::open(root, game).context(TOLD)?;
    if !whole {
        return Ok(vec![]);
    }
    for s in folder.list("scenes", "toml") {
        SceneDesc::load(&folder, &s).with_context(|| format!("{TOLD}: scene {s}"))?;
    }
    let mut all = vec![];
    for (prefab, why) in broken(&folder) {
        if !before.contains_key(&prefab) {
            return Err(anyhow!(why).context(format!("{TOLD}: prefab {prefab}")));
        }
        all.push(look(format!("prefabs/{prefab}.toml"), format!("{OLD}: {why}")));
    }
    let own = |why: &String| Some(why.split_once(".luau")?.0.rsplit([' ', '\'']).next()?.to_string());
    for why in gather(&folder.packs).failed {
        all.push(look(own(&why).map_or("scripts/components".into(), |f| f + ".luau"), why));
    }
    Ok(all)
}
