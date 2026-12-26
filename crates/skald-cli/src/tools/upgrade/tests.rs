use super::*;
use skald_core::assets::Folder;
use skald_upgrade::Change;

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
    let dry = run(&root, &game, &Opts { dry: true, objects, ..Default::default() }).unwrap();
    assert_eq!(dry["changed"], json!(changed));
    assert_eq!(texts(), [HEAD, SCENE]);
    let told = run(&root, &game, &Opts { objects, ..Default::default() }).unwrap();
    let kept = std::path::PathBuf::from(told["old_files"].as_str().unwrap());
    assert_eq!(std::fs::read_to_string(kept.join("game.toml")).unwrap(), HEAD);
    let again = run(&root, &game, &Opts { objects, ..Default::default() }).unwrap();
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
        let told = run(&root, &game, &Opts { objects: true, ..Default::default() }).unwrap();
        assert!(told["changed"].as_array().unwrap().len() > 1, "{kind}: {told}");
        let alone = crate::tools::TestOpts { jobs: Some(1), ..Default::default() };
        let bots = crate::tools::test(&root, &game, alone, |_| {}).unwrap();
        wrong.extend(bots.iter().filter(|b| !b.ok).map(|b| format!("{kind}: {}", b.line())));
        std::fs::remove_dir_all(at.join(kind)).ok();
    }
    assert!(wrong.is_empty(), "{}", wrong.join("\n"));
    std::fs::remove_dir_all(at).ok();
}

struct Place(PathBuf);
impl Place {
    fn new(name: &str, more: &[(&str, &str)]) -> Self {
        let dir = std::env::temp_dir().join(format!("skald-cli-upgrade-{name}-{}", std::process::id()));
        std::fs::remove_dir_all(&dir).ok();
        for (file, text) in [("game.toml", HEAD), ("scenes/start.toml", SCENE)].iter().chain(more) {
            std::fs::create_dir_all(dir.join(file).parent().unwrap()).unwrap();
            std::fs::write(dir.join(file), text).unwrap();
        }
        Self(dir)
    }
}
impl Drop for Place {
    fn drop(&mut self) {
        std::fs::remove_dir_all(&self.0).ok();
    }
}

#[test]
fn an_upgrade_is_taken_back_with_one_command() {
    let place = Place::new("undo", &[("scripts/parts/drum.luau", "local Drum = {}\nreturn Drum\n")]);
    let (root, game) = Workspace::of(&place.0, &place.0);
    let undo = |dry| run(&root, &game, &Opts { dry, undo: true, ..Default::default() });
    assert!(undo(false).unwrap_err().to_string().contains("no upgrade of this game"));
    let before = files(&place.0).unwrap();
    run(&root, &game, &Opts::default()).unwrap();
    let between = files(&place.0).unwrap();
    run(&root, &game, &Opts { objects: true, ..Default::default() }).unwrap();
    let after = files(&place.0).unwrap();
    assert!(before != between && between != after);
    let dry = undo(true).unwrap();
    assert!(dry["taken_back"].as_array().unwrap().contains(&json!("scripts/parts/drum.luau")), "{dry}");
    assert_eq!(files(&place.0).unwrap(), after);
    let told = undo(false).unwrap();
    assert_eq!(files(&place.0).unwrap(), between, "{told}");
    assert!(Path::new(told["new_files"].as_str().unwrap()).join("scenes/start.toml").exists());
    undo(false).unwrap();
    assert_eq!(files(&place.0).unwrap(), before, "the upgrade before that one");
    assert!(undo(false).is_err());
}

#[test]
fn a_script_the_upgrade_would_break_stops_it() {
    let change = |before: &str| Change {
        old: "scripts/a.luau".into(),
        new: "scripts/a.luau".into(),
        before: before.into(),
        after: "local = 1\n".into(),
    };
    let plan = |before: &str| Plan { changes: vec![change(before)], look_at: vec![] };
    let told = loads::scripts(&plan("local a = 1\n")).unwrap_err().to_string();
    assert!(told.contains("upgrade of scripts/a.luau went wrong, nothing was changed"), "{told}");
    let all = loads::scripts(&plan("local = 2\n")).unwrap();
    assert!(all.len() == 1 && all[0].why.contains("before the upgrade as well"), "{all:?}");
}

#[test]
fn a_prefab_no_scene_uses_is_read_as_well() {
    let place = Place::new("prefab", &[("prefabs/hut.toml", "[[object]]\nname = \"hut\"\nmodle = 5\npos = 3\n")]);
    let (root, game) = Workspace::of(&place.0, &place.0);
    let told = format!("{:#}", loads::loads(&root, &game, true, &Default::default()).unwrap_err());
    assert!(told.contains("prefab hut"), "{told}");
    let all = loads::loads(&root, &game, true, &loads::prefabs(&root, &game)).unwrap();
    assert!(all.len() == 1 && all[0].file == "prefabs/hut.toml", "{all:?}");
}

#[test]
fn an_upgrade_to_objects_says_what_saved_games_lose() {
    let scene = "[[entity]]\nname = \"a\"\nmodel = \"a\"\nparts.spin = { speed = 20 }\n";
    let place = Place::new("saves", &[("scenes/start.toml", scene)]);
    let (root, game) = Workspace::of(&place.0, &place.0);
    let told = |dry, objects| run(&root, &game, &Opts { dry, objects, ..Default::default() }).unwrap();
    assert!(told(true, false).get("saved_games").is_none());
    for dry in [true, false] {
        let told = told(dry, true);
        assert!(told["saved_games"].as_str().unwrap().contains("health is full"), "{told}");
    }
    assert!(told(false, true).get("saved_games").is_none(), "there is nothing left to upgrade");
    let plain = Place::new("no_saves", &[]);
    let (root, game) = Workspace::of(&plain.0, &plain.0);
    let told = run(&root, &game, &Opts { objects: true, ..Default::default() }).unwrap();
    assert!(told.get("saved_games").is_none(), "{told}");
}
