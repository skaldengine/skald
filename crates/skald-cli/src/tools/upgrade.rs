use super::package;
use crate::crash;
use anyhow::{Context, Result};
use serde_json::{Value, json};
use skald_core::{
    assets::Folder,
    effects::Library,
    files::{RELEASE as ENGINE, Workspace},
    scene::SceneDesc,
    script::all_std,
};
use skald_packages::lacks::{Thing, lacks};
use skald_upgrade::{Plan, files, plan, recover, write};
use std::{
    path::Path,
    time::{SystemTime, UNIX_EPOCH},
};

const BACK: &str = "An earlier upgrade had not finished. It was taken back first";

#[derive(clap::Args)]
pub struct Opts {
    #[arg(long, help = "Only say what would change, write nothing")]
    dry: bool,
    #[arg(long, help = "Also turn scenes, prefabs and scripts into objects, the new form of a game")]
    objects: bool,
    #[arg(long, help = "Also add the packages that have what the game uses and the engine no longer brings")]
    packages: bool,
}

pub fn hint(root: &Workspace, game: &str) -> Option<String> {
    skald_upgrade::hint(&root.game(game)).map(|told| format!("Hint: {told}"))
}
pub fn all(root: &Workspace, game: &str, o: &Opts) -> Result<Value> {
    let back = !o.dry && recover(&root.game(game))?;
    let (mut missing, mut added) = (missing(&root.game(game)), vec![]);
    if !missing.is_empty() && !o.dry && (o.packages || wants(&missing)?) {
        package::add_to(root, game, &missing)?;
        added = std::mem::take(&mut missing);
    }
    let mut value = run(root, game, o)?;
    if back {
        value["note"] = json!(BACK);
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
    let dir = root.game(game);
    if o.dry {
        return Ok(answer(&plan(&files(&dir)?, ENGINE, o.objects)?, json!({ "dry": true })));
    }
    let back = recover(&dir)?;
    let plan = plan(&files(&dir)?, ENGINE, o.objects)?;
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
        more["note"] = json!(BACK);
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
mod old_words;

#[cfg(test)]
mod tests {
    use super::*;

    const HEAD: &str = "title = \"T\"\nstart = \"start\"\n";
    const SCENE: &str = "[[entity]]\nname = \"a\"\nmodel = \"a\"\n";

    fn upgraded(name: &str, objects: bool, changed: &[&str]) -> [String; 2] {
        let dir = std::env::temp_dir().join(format!("skald-cli-upgrade-{name}-{}", std::process::id()));
        std::fs::remove_dir_all(&dir).ok();
        std::fs::create_dir_all(dir.join("scenes")).unwrap();
        std::fs::write(dir.join("game.toml"), HEAD).unwrap();
        std::fs::write(dir.join("scenes/start.toml"), SCENE).unwrap();
        let (root, game) = Workspace::of(&dir, &dir);
        let texts = || ["game.toml", "scenes/start.toml"].map(|f| std::fs::read_to_string(dir.join(f)).unwrap());
        let dry = run(&root, &game, &Opts { dry: true, objects, packages: false }).unwrap();
        assert_eq!(dry["changed"], json!(changed));
        assert_eq!(texts(), [HEAD, SCENE]);
        let told = run(&root, &game, &Opts { dry: false, objects, packages: false }).unwrap();
        let kept = std::path::PathBuf::from(told["old_files"].as_str().unwrap());
        assert_eq!(std::fs::read_to_string(kept.join("game.toml")).unwrap(), HEAD);
        let again = run(&root, &game, &Opts { dry: false, objects, packages: false }).unwrap();
        assert_eq!(again, json!({ "changed": [], "look_at": [] }));
        Folder::open(&root, &game).unwrap();
        let after = texts();
        std::fs::remove_dir_all(dir).ok();
        after
    }

    #[test]
    fn an_old_game_gets_the_version_once_and_still_loads() {
        let [head, scene] = upgraded("version", false, &["game.toml"]);
        assert_eq!((head, &*scene), (format!("engine = \"{ENGINE}\"\n{HEAD}"), SCENE));
    }

    #[test]
    fn an_old_game_becomes_objects_once_and_still_loads() {
        let [head, scene] = upgraded("objects", true, &["scenes/start.toml", "game.toml"]);
        assert_eq!(head, format!("engine = \"{ENGINE}\"\nformat = 2\n{HEAD}"));
        assert_eq!(scene, "[[object]]\nname = \"a\"\nmodel = \"a\"\n");
    }

    #[test]
    fn upgraded_games_are_played_to_the_end_by_their_bots() {
        let at = std::env::temp_dir().join(format!("skald-cli-played-{}", std::process::id()));
        std::fs::create_dir_all(&at).unwrap();
        let home = std::path::Path::new(concat!(env!("CARGO_MANIFEST_DIR"), "/../.."));
        let mut wrong = vec![];
        for kind in ["firstperson", "platformer", "thirdperson", "rpg2d"] {
            crate::new::create(home, &at, kind, kind).unwrap();
            let (root, game) = Workspace::of(home, &at.join(kind));
            let told = run(&root, &game, &Opts { dry: false, objects: true, packages: false }).unwrap();
            assert!(told["changed"].as_array().unwrap().len() > 1, "{kind}: {told}");
            let alone = crate::tools::TestOpts { jobs: Some(1), ..Default::default() };
            let bots = crate::tools::test(&root, &game, alone, |_| {}).unwrap();
            wrong.extend(bots.iter().filter(|b| !b.ok).map(|b| format!("{kind}: {}", b.line())));
            std::fs::remove_dir_all(at.join(kind)).ok();
        }
        assert!(wrong.is_empty(), "{}", wrong.join("\n"));
        std::fs::remove_dir_all(at).ok();
    }
}
