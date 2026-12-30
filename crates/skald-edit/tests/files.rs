mod support;

use skald_edit::{Plan, Project, Value, json};
use std::{collections::BTreeMap, path::PathBuf};
use support::Place;

const START: &str = "# the yard\n[env]\nsky_image = \"dusk\"   # soft\n\n[[entity]]\nname = \"rock\"\nmodel = \"rock\"\n\
                     collider = { shape = \"box\" }\n\n[[scatter]]\nmodels = [\"rock\", \"fir\"]\n\n[[emitter]]\n\
                     name = \"wind\"\nsound = \"wind\"\n\n[[prefab]]\nprefab = \"yard/cart\"\n";
const SCRIPT: &str = "local kind = \"rock\"\nworld:spawn{ model = \"rock\", pos = v3(0, 1, 0) }\n\
                      audio:loop(\"wind\", \"wind\", 1)\nlocal n = 3\nworld:spawn{ model = \"ro\" .. n }\n\
                      local cart = data(\"prefabs/yard/cart\")\n";

fn game(name: &str) -> (Place, Project) {
    let g = Place::new(
        name,
        &[
            ("scenes/s.toml", START),
            ("scripts/s.luau", SCRIPT),
            ("models/rock.skraw", "raw rock"),
            ("models/fir.skraw", "raw fir"),
            ("textures/wall_base.png", "base"),
            ("textures/wall_norm.png", "norm"),
            ("textures/wall_orm.png", "orm"),
            ("textures/wallpaper_base.png", "paper"),
            ("sounds/wind.wav", "wind"),
            ("sounds/step_1.wav", "one"),
            ("skies/dusk.hdr", "sky"),
            ("materials.toml", "[wall]\na = { set = \"wall\", size = 2 }   # rough\n"),
            ("prefabs/yard/cart.toml", "[[entity]]\nmodel = \"rock\"\n"),
            ("prefabs/yard/deep/wheel.toml", "[[prefab]]\nprefab = \"yard/cart\"\n"),
            ("sprites/city.toml", "image = \"city\"\nnormal = \"city_n\"\n"),
            ("sprites/city.png", "c"),
            ("sprites/city_n.png", "n"),
            ("notes/todo.md", "words"),
        ],
    );
    let mut p = Project::new(g.game());
    p.trash = bin(&g);
    p.open_scene("s").unwrap();
    (g, p)
}
fn all(g: &Place) -> BTreeMap<String, Vec<u8>> {
    fn walk(dir: PathBuf, at: String, out: &mut BTreeMap<String, Vec<u8>>) {
        for e in std::fs::read_dir(dir).unwrap() {
            let e = e.unwrap();
            let name = format!("{at}/{}", e.file_name().to_string_lossy());
            if e.path().is_dir() {
                out.insert(format!("{name}/"), vec![]);
                walk(e.path(), name, out);
            } else {
                out.insert(name, std::fs::read(e.path()).unwrap());
            }
        }
    }
    let mut out = BTreeMap::new();
    walk(g.game(), String::new(), &mut out);
    out
}
fn bin(g: &Place) -> PathBuf {
    g.0.join("cache/trash")
}
fn to(p: &Project, from: &str, to: &str) -> Plan {
    p.plan_move(&[(from.into(), to.into())])
}
fn places(plan: &Plan) -> Vec<(&str, u32, bool)> {
    plan.places.iter().map(|p| (p.found.file.as_str(), p.found.line, p.on)).collect()
}

#[test]
fn a_model_changes_its_name_everywhere_and_one_undo_brings_all_back() {
    let (g, mut p) = game("files_model");
    let before = all(&g);
    let plan = to(&p, "models/rock.skraw", "models/stone.skraw");
    assert!(plan.refusals.is_empty(), "{:?}", plan.refusals);
    assert_eq!(
        places(&plan),
        [
            ("prefabs/yard/cart.toml", 2, true),
            ("scenes/s.toml", 6, false),
            ("scenes/s.toml", 7, true),
            ("scenes/s.toml", 11, true),
            ("scripts/s.luau", 1, false),
            ("scripts/s.luau", 2, true),
        ]
    );
    assert_eq!(plan.guesses.iter().map(|x| (x.line, x.name.as_str())).collect::<Vec<_>>(), [(5, "rock")]);
    assert_eq!(all(&g), before);
    let thing = p.find("s", "rock").unwrap();
    p.carry_out(&plan).unwrap();
    assert_eq!((g.read("models/stone.skraw"), g.game().join("models/rock.skraw").exists()), ("raw rock".into(), false));
    let new = START.replace("model = \"rock\"", "model = \"stone\"").replace("[\"rock\"", "[\"stone\"");
    assert_eq!(g.read("scenes/s.toml"), new);
    assert!(g.read("scripts/s.luau").starts_with("local kind = \"rock\"\nworld:spawn{ model = \"stone\""));
    assert!(!p.is_dirty() && p.find("s", "rock") == Some(thing));
    assert_eq!(p.steps(), (vec![("Rename rock.skraw to stone.skraw", false)], 1));
    assert_eq!(p.undo().as_deref(), Some("Rename rock.skraw to stone.skraw"));
    assert_eq!(all(&g), before);
    p.redo().unwrap();
    assert_eq!(g.read("scenes/s.toml"), new);
    p.undo().unwrap();
    assert_eq!(all(&g), before);
}
#[test]
fn files_that_belong_together_go_together() {
    let (g, mut p) = game("files_family");
    let before = all(&g);
    let plan = to(&p, "textures/wall_norm.png", "textures/brick_norm.png");
    assert_eq!((plan.moves.len(), places(&plan)), (3, vec![("materials.toml", 2, true)]));
    p.carry_out(&plan).unwrap();
    assert_eq!(g.read("textures/brick_base.png"), "base");
    assert_eq!(g.read("textures/wallpaper_base.png"), "paper");
    assert_eq!(g.read("materials.toml"), "[wall]\na = { set = \"brick\", size = 2 }   # rough\n");
    let plan = to(&p, "sprites/city.png", "sprites/old/town.png");
    p.carry_out(&plan).unwrap();
    assert_eq!(g.read("sprites/old/town.toml"), "image = \"town\"\nnormal = \"town_n\"\n");
    assert_eq!(g.read("sprites/old/town_n.png"), "n");
    p.undo().unwrap();
    p.undo().unwrap();
    assert_eq!(all(&g), before);
}
#[test]
fn a_folder_takes_everything_in_it_along() {
    let (g, mut p) = game("files_folder");
    let before = all(&g);
    let plan = to(&p, "prefabs/yard", "prefabs/farm");
    assert_eq!(
        places(&plan),
        [("prefabs/yard/deep/wheel.toml", 2, true), ("scenes/s.toml", 18, true), ("scripts/s.luau", 6, true),]
    );
    p.carry_out(&plan).unwrap();
    assert!(!g.game().join("prefabs/yard").exists());
    assert_eq!(g.read("prefabs/farm/deep/wheel.toml"), "[[prefab]]\nprefab = \"farm/cart\"\n");
    assert!(g.read("scripts/s.luau").ends_with("data(\"prefabs/farm/cart\")\n"));
    assert!(p.has("prefabs/farm/cart.toml") && !p.has("prefabs/yard/cart.toml"));
    p.undo().unwrap();
    assert_eq!(all(&g), before);
    assert!(p.has("prefabs/yard/cart.toml"));
    p.carry_out(&to(&p, "notes", "old/notes")).unwrap();
    assert_eq!(g.read("old/notes/todo.md"), "words");
    p.undo().unwrap();
    assert_eq!(all(&g), before);
}
#[test]
fn a_scene_brings_its_parts_and_its_script() {
    let (g, mut p) = game("files_scene");
    g.write("scenes/s/wood.toml", "[[entity]]\nname = \"log\"\n");
    p.refresh().unwrap();
    let (before, log) = (all(&g), p.find("s", "log").unwrap());
    p.carry_out(&to(&p, "scenes/s.toml", "scenes/barn.toml")).unwrap();
    assert!(g.read("game.toml").contains("start = \"barn\""));
    assert_eq!(p.info(log).unwrap().file, "scenes/barn/wood.toml");
    assert_eq!(g.read("scripts/barn.luau"), SCRIPT);
    assert_eq!(p.find("barn", "log"), Some(log));
    g.write("scenes/barn/new.toml", "[[entity]]\nname = \"new\"\n");
    p.refresh().unwrap();
    assert!(p.find("barn", "new").is_some());
    p.undo().unwrap();
    std::fs::remove_file(g.game().join("scenes/barn/new.toml")).ok();
    p.refresh().unwrap();
    p.undo().unwrap();
    assert_eq!(p.find("s", "log"), Some(log));
    assert_eq!(g.read("scenes/s.toml"), String::from_utf8(before["/scenes/s.toml"].clone()).unwrap());
}
#[test]
fn what_is_deleted_lies_in_the_trash_and_comes_back() {
    let (g, mut p) = game("files_trash");
    let before = all(&g);
    let lamp = p.find("s", "rock").unwrap();
    p.transact("Glow", |p| p.set(lamp, "glow", 2.into())).unwrap();
    p.save().unwrap();
    let glows = all(&g);
    let plan = p.plan_delete(&["models/rock.skraw".into(), "prefabs/yard".into()], None);
    assert!(plan.refusals.is_empty() && plan.places.iter().all(|p| !p.on));
    p.carry_out(&plan).unwrap();
    assert!(!g.game().join("models/rock.skraw").exists() && !g.game().join("prefabs/yard").exists());
    let kept = std::fs::read_dir(bin(&g)).unwrap().next().unwrap().unwrap().path();
    assert_eq!(std::fs::read_to_string(kept.join("models/rock.skraw")).unwrap(), "raw rock");
    assert_eq!(std::fs::read_to_string(kept.join("prefabs/yard/cart.toml")).unwrap(), "[[entity]]\nmodel = \"rock\"\n");
    p.undo().unwrap();
    assert_eq!(all(&g), glows);
    p.undo().unwrap();
    p.save().unwrap();
    assert_eq!(all(&g), before);
    let plan = p.plan_delete(&["models/rock.skraw".into()], Some("fir"));
    p.carry_out(&plan).unwrap();
    assert!(g.read("scenes/s.toml").contains("models = [\"fir\", \"fir\"]"));
    p.undo().unwrap();
    assert_eq!(all(&g), before);
}
#[test]
fn a_model_moves_into_a_folder_and_takes_the_folder_into_its_name() {
    let (g, mut p) = game("files_deeper");
    let plan = to(&p, "models/rock.skraw", "models/old/rock.skraw");
    assert!(plan.refusals.is_empty(), "{:?}", plan.refusals);
    p.carry_out(&plan).unwrap();
    assert_eq!(g.read("models/old/rock.skraw"), "raw rock");
    assert!(g.read("scenes/s.toml").contains("models = [\"old/rock\", \"fir\"]"));
    assert!(g.read("prefabs/yard/cart.toml").contains("model = \"old/rock\""));
    p.undo().unwrap();
    assert!(g.read("scenes/s.toml") == START && g.game().join("models/rock.skraw").exists());
}
#[test]
fn what_would_break_the_game_is_refused_and_nothing_changes() {
    let (g, mut p) = game("files_no");
    let before = all(&g);
    let says = |p: &Project, from: &str, new: &str, part: &str| {
        let plan = to(p, from, new);
        assert!(plan.refusals.iter().any(|r| r.contains(part)), "{from} to {new}: {:?}", plan.refusals);
    };
    says(&p, "models/rock.skraw", "props/rock.skraw", "has to stay in the folder models/");
    says(&p, "textures/wall_base.png", "textures/old/wall_base.png", "not in folders inside");
    says(&p, "scenes/s.toml", "scenes/regions/s.toml", "write the new name");
    says(&p, "models/rock.skraw", "models/rock.glb", "has to end with .skraw");
    says(&p, "models/rock.skraw", "models/fir.skraw", "There is already a model called fir");
    says(&p, "models/rock.skraw", "models/FIR.skraw", "already");
    says(&p, "models/rock.skraw", "models/my rock.skraw", "only letters");
    says(&p, "models", "meshes", "has to keep its name");
    says(&p, "materials.toml", "stuff.toml", "under this name");
    says(&p, "game.toml", "play.toml", "a game");
    says(&p, "scripts/s.luau", "scripts/t.luau", "scene");
    says(&p, "notes", "notes/more", "into itself");
    says(&p, "notes/todo.md", "notes/a:b.md", "drive");
    says(&p, "notes/todo.md", "cache/todo.md", "does not belong");
    says(&p, "nothing.md", "notes/x.md", "There is no nothing.md");
    assert!(p.plan_delete(&["scenes/s.toml".into()], None).refusals[0].contains("begins"));
    let plan = to(&p, "models/rock.skraw", "models/stone.skraw");
    g.write("models/stone.skraw", "somebody else");
    assert!(p.carry_out(&plan).is_err());
    std::fs::remove_file(g.game().join("models/stone.skraw")).unwrap();
    assert_eq!((all(&g), p.steps().1, p.is_dirty()), (before, 0, false));
}
#[test]
fn an_undo_that_cannot_happen_says_why_and_can_be_tried_again() {
    let (g, mut p) = game("files_stuck");
    let before = all(&g);
    p.carry_out(&to(&p, "models/rock.skraw", "models/stone.skraw")).unwrap();
    g.write("models/rock.skraw", "a new one");
    let now = all(&g);
    assert!(p.undo().is_none());
    assert!(p.take_trouble().unwrap().contains("there already"));
    assert_eq!((all(&g), p.steps().1, p.is_dirty()), (now, 1, false));
    std::fs::remove_file(g.game().join("models/rock.skraw")).unwrap();
    p.undo().unwrap();
    assert_eq!(all(&g), before);
}
#[test]
fn a_new_folder_and_notes_about_what_nobody_can_see() {
    let (g, mut p) = game("files_new");
    let before = all(&g);
    p.make_folder("prefabs/town/north").unwrap();
    assert!(g.game().join("prefabs/town/north").is_dir());
    assert!(p.make_folder("prefabs/Town").is_err());
    p.undo().unwrap();
    assert_eq!(all(&g), before);
    p.rename_asset(skald_edit::Named::Prefab, "yard/cart", "yard/wagon", &[]).unwrap();
    p.save().unwrap();
    assert!(!p.unsaved().contains_key("prefabs/yard/cart.toml"));
    p.undo().unwrap();
    p.save().unwrap();
    assert_eq!(all(&g), before);
    let plan = to(&p, "sounds/step_1.wav", "sounds/boot_1.wav");
    assert!(plan.notes[0].contains("versions of the sound step"));
}
#[test]
fn commands_say_what_would_change_and_do_it() {
    let (g, mut p) = game("files_commands");
    let before = all(&g);
    let mut act = |name: &str, with: Value| p.act(name, &with.into());
    let list = act("file.list", json!({ "folder": "models" })).unwrap();
    assert_eq!(list.more["files"][0], json!({ "file": "models/fir.skraw", "kind": "model" }));
    assert_eq!(list.more["count"], 2);
    let uses = act("file.uses", json!({ "file": "models/rock.skraw" })).unwrap();
    assert_eq!(uses.more["uses"].as_array().unwrap().len(), 6);
    assert!(uses.warnings[0].contains("scripts/s.luau:5 puts a name together that may be rock"));
    let with = json!({ "file": "models/rock.skraw", "to": "models/stone.skraw", "dry": true });
    let dry = act("file.move", with.clone()).unwrap();
    assert_eq!((dry.changed.len(), dry.changed[0].new.clone()), (5, json!("stone")));
    assert!(act("file.folder", json!({ "path": "models", "dry": true })).is_err());
    assert_eq!(all(&g), before);
    let mut with = with;
    with["dry"] = json!(false);
    assert_eq!(act("file.move", with).unwrap().undo.as_deref(), Some("Rename rock.skraw to stone.skraw"));
    assert!(g.read("scenes/s.toml").contains("model = \"stone\""));
    act("edit.undo", json!({})).unwrap();
    act("file.delete", json!({ "file": "notes/todo.md" })).unwrap();
    act("edit.undo", json!({})).unwrap();
    assert_eq!(all(&g), before);
}
