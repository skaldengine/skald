mod support;

use skald_edit::{Project, Value, actions::Answer, json};
use std::{collections::BTreeMap, path::PathBuf};
use support::Place;

const MILL: &str = "script = \"scripts/mill.luau\"\n\n[[entity]]\nname = \"mill\"\nmodel = \"rock\"\n\
                    paint = { stone = \"moss\" }\n\n[[prefab]]\nprefab = \"yard/cart\"\n";
const SCRIPT: &str = "function start()\n    world:load(\"mill\")\n    world:load(\"s\")\nend\n";
const MATERIALS: &str = "[stone]\nrough = 1\n\n[moss]\nrough = 0.9\n[moss.a]\nset = \"wall\"\n";

fn game(name: &str) -> (Place, Project) {
    let g = Place::new(
        name,
        &[
            ("scenes/s.toml", "[[entity]]\nname = \"door\"\nscene = \"mill\"\nmaterial = \"moss\"\n"),
            ("scenes/mill.toml", MILL),
            ("scenes/mill/wood.toml", "[[entity]]\nname = \"log\"\nmodel = \"rock\"\n"),
            ("scripts/mill.luau", SCRIPT),
            ("models/rock.skraw", "raw rock"),
            ("models/fir.skraw", "raw fir"),
            ("materials.toml", MATERIALS),
            ("prefabs/yard/cart.toml", "[[entity]]\r\nmodel = \"rock\"\r\n"),
            ("prefabs/yard/deep/wheel.toml", "[[prefab]]\r\nprefab = \"yard/cart\"\r\n"),
            ("sprites/city.toml", "image = \"city\"\n"),
            ("sprites/city.png", "c"),
        ],
    );
    let mut p = Project::new(g.game());
    p.trash = g.0.join("cache/trash");
    p.open_scene("s").unwrap();
    (g, p)
}
fn all(g: &Place) -> BTreeMap<PathBuf, Vec<u8>> {
    let files = skald_core::files::walk(g.game());
    files.into_iter().map(|f| (f.clone(), std::fs::read(f).unwrap())).collect()
}
fn act(p: &mut Project, name: &str, with: Value) -> Answer {
    p.act(name, &with.into()).unwrap_or_else(|e| panic!("{name}: {e:#}"))
}
fn no(p: &mut Project, name: &str, with: Value) -> String {
    format!("{:#}", p.act(name, &with.into()).expect_err(name))
}
fn undo(p: &mut Project) {
    act(p, "edit.undo", json!({}));
    p.save().unwrap();
}

#[test]
fn a_name_finds_its_file_and_a_wrong_one_the_closest() {
    let (_g, mut p) = game("assets_names");
    let mut uses = |file: &str| act(&mut p, "file.uses", json!({ "file": file })).more["uses"].clone();
    assert_eq!(uses("model:rock"), uses("models/rock.skraw"));
    assert_eq!(uses("prefab:yard/cart").as_array().unwrap().len(), 2);
    assert_eq!(uses("scene:mill")[0]["file"], "scenes/s.toml");
    let moss = uses("material:moss");
    let sure = moss.as_array().unwrap().iter().filter(|u| u["sure"] == json!(true)).count();
    assert_eq!(sure, 2);
    let mut says = |file: &str| no(&mut p, "file.uses", json!({ "file": file }));
    assert_eq!(says("model:rocks"), "There is no model called rocks, did you mean rock?");
    assert_eq!(says("material:mos"), "There is no material called mos, did you mean moss?");
    assert_eq!(says("modell:rock"), "'modell' is no kind of file, did you mean model?");
    assert_eq!(says("rock"), "There is no 'rock' in this game, did you mean model:rock?");
}
#[test]
fn a_copied_scene_brings_its_parts_and_its_script_and_names_itself() {
    let (g, mut p) = game("assets_scene");
    let before = all(&g);
    let dry = act(&mut p, "file.copy", json!({ "file": "scene:mill", "to": "barn", "dry": true }));
    assert_eq!(dry.more["copied"].as_array().unwrap().len(), 3);
    assert_eq!(all(&g), before);
    let done = act(&mut p, "file.copy", json!({ "file": "scene:mill", "to": "barn" }));
    assert_eq!((done.changed.clone(), done.more["copied"].clone()), (dry.changed, dry.more["copied"].clone()));
    assert_eq!(g.read("scenes/barn.toml"), MILL.replace("scripts/mill", "scripts/barn"));
    assert_eq!(g.read("scenes/barn/wood.toml"), "[[entity]]\nname = \"log\"\nmodel = \"rock\"\n");
    assert_eq!(g.read("scripts/barn.luau"), SCRIPT.replace("\"mill\"", "\"barn\""));
    let after = all(&g);
    assert!(before.iter().all(|(f, text)| after[f] == *text));
    assert_eq!(p.undo().as_deref(), Some("Copy mill.toml to barn.toml"));
    assert_eq!(all(&g), before);
    p.redo().unwrap();
    assert_eq!(all(&g), after);
}
#[test]
fn copies_keep_what_they_were_and_never_land_on_something() {
    let (g, mut p) = game("assets_copies");
    act(&mut p, "file.copy", json!({ "file": "prefabs/yard", "to": "prefabs/farm" }));
    assert_eq!(g.read("prefabs/farm/deep/wheel.toml"), "[[prefab]]\r\nprefab = \"farm/cart\"\r\n");
    act(&mut p, "file.copy", json!({ "file": "sprite:city", "to": "old/town" }));
    assert_eq!(
        (g.read("sprites/old/town.toml"), g.read("sprites/old/town.png")),
        ("image = \"town\"\n".into(), "c".into())
    );
    act(&mut p, "file.copy", json!({ "file": "model:rock", "to": "model:stone" }));
    assert_eq!((g.read("models/stone.skraw"), g.read("models/rock.skraw")), ("raw rock".into(), "raw rock".into()));
    let before = all(&g);
    let mut says = |file: &str, to: &str| no(&mut p, "file.copy", json!({ "file": file, "to": to }));
    assert!(says("model:rock", "fir").contains("There is already a model called fir"));
    assert!(says("model:rock", "rock").contains("another name"));
    assert!(says("model:rock", "scene:rock").contains("is no scene"));
    assert!(says("materials.toml", "more.toml").contains("under this name"));
    assert_eq!(all(&g), before);
}
#[test]
fn deleting_says_what_still_names_it_and_where_it_lies() {
    let (g, mut p) = game("assets_delete");
    let before = all(&g);
    let gone = act(&mut p, "file.delete", json!({ "file": "model:rock" }));
    assert_eq!(
        gone.warnings[0],
        "3 places still name what is deleted, in 3 files. --instead NAME gives them another one"
    );
    let bin = PathBuf::from(gone.more["trash"].as_str().unwrap());
    assert_eq!(std::fs::read_to_string(bin.join("models/rock.skraw")).unwrap(), "raw rock");
    undo(&mut p);
    assert_eq!(all(&g), before);
    let mut says = |name: &str| no(&mut p, "file.delete", json!({ "file": "model:rock", "instead": name }));
    assert!(says("fur").contains("There is no model called fur, did you mean fir?"));
    assert!(says("rock").contains("choose another model"));
    assert_eq!(all(&g), before);
    let gone = act(&mut p, "file.delete", json!({ "file": "model:rock", "instead": "fir" }));
    assert_eq!((gone.changed.len(), gone.more["moved"].as_array().unwrap().len(), gone.warnings.len()), (4, 1, 0));
    assert!(g.read("scenes/mill/wood.toml").contains("model = \"fir\""));
    undo(&mut p);
    assert_eq!(all(&g), before);
}
#[test]
fn a_material_is_renamed_copied_moved_and_deleted_like_a_file() {
    let (g, mut p) = game("assets_material");
    let before = all(&g);
    let dry = act(&mut p, "file.move", json!({ "file": "material:moss", "to": "fern", "dry": true }));
    assert_eq!((dry.changed.len(), all(&g) == before, p.is_dirty()), (2, true, false));
    act(&mut p, "file.move", json!({ "file": "material:moss", "to": "fern" }));
    assert_eq!(g.read("materials.toml"), MATERIALS.replace("[moss", "[fern"));
    assert!(g.read("scenes/s.toml").contains("material = \"fern\""));
    assert!(g.read("scenes/mill.toml").contains("stone = \"fern\""));
    undo(&mut p);
    assert_eq!(all(&g), before);
    act(&mut p, "file.copy", json!({ "file": "material:moss", "to": "material:fern" }));
    assert!(g.read("materials.toml").contains("[fern.a]") && g.read("materials.toml").contains("[moss.a]"));
    act(&mut p, "file.move", json!({ "file": "material:fern", "to": "materials/plants.toml" }));
    assert!(g.read("materials/plants.toml").contains("[fern.a]") && !g.read("materials.toml").contains("[fern"));
    undo(&mut p);
    undo(&mut p);
    let gone = act(&mut p, "file.delete", json!({ "file": "material:moss" }));
    assert!(gone.warnings[0].starts_with("2 places still name what is deleted, in 2 files."), "{:?}", gone.warnings);
    let bin = PathBuf::from(gone.more["trash"].as_str().unwrap());
    assert!(std::fs::read_to_string(bin.join("materials.toml")).unwrap().contains("[moss.a]"));
    assert!(!g.read("materials.toml").contains("moss"));
    undo(&mut p);
    act(&mut p, "file.delete", json!({ "file": "material:moss", "instead": "stone" }));
    assert!(g.read("scenes/s.toml").contains("material = \"stone\""));
}
#[test]
fn a_material_inside_of_a_model_keeps_its_name() {
    let (g, mut p) = game("assets_worn");
    let head = r#"{"verts":0,"tris":0,"materials":["moss"]}"#;
    g.write("models/hut.skraw", &format!("SKRW{}\0\0\0{head}", head.len() as u8 as char));
    let before = all(&g);
    let uses = act(&mut p, "file.uses", json!({ "file": "material:moss" }));
    assert!(uses.warnings.iter().any(|w| w == "Models carry this name inside their files: hut"));
    for (name, with) in [
        ("file.move", json!({ "file": "material:moss", "to": "fern" })),
        ("file.delete", json!({ "file": "material:moss" })),
    ] {
        assert!(no(&mut p, name, with).contains("carry the name moss inside their files: hut"));
    }
    assert_eq!(all(&g), before);
}
#[test]
fn a_new_scene_of_a_game_of_objects_is_made_of_objects() {
    let (g, mut p) = game("assets_new_objects");
    g.write("game.toml", &format!("format = 2\n{}", g.read("game.toml")));
    act(&mut p, "scene.new", json!({ "name": "harbour" }));
    p.save().unwrap();
    let scene = g.read("scenes/harbour.toml");
    assert!(scene.contains("\n[[object]]\nname = \"key\"\n") && !scene.contains("[[light]]"), "{scene}");
    let read = skald_core::scene::SceneDesc::load(&g.assets(), "harbour").unwrap();
    assert!(read.entity.iter().any(|e| e.name == "key" && e.light.is_some()));
}
#[test]
fn a_new_scene_has_a_script_and_keeps_one_that_is_there() {
    let (g, mut p) = game("assets_new");
    g.write("scripts/yard.luau", "return {}\n");
    let before = all(&g);
    let made = act(&mut p, "scene.new", json!({ "name": "harbour" }));
    assert_eq!(made.more["files"], json!(["scenes/harbour.toml", "scripts/harbour.luau"]));
    p.save().unwrap();
    let scene = g.read("scenes/harbour.toml");
    assert!(scene.contains("\n[[light]]\nname = \"key\"\n") && !scene.contains("{lamp}"), "{scene}");
    assert_eq!([scene, g.read("scripts/harbour.luau")], skald_edit::scene_texts("harbour", &g.read("game.toml")));
    assert!(skald_core::scene::SceneDesc::load(&g.assets(), "harbour").is_ok());
    undo(&mut p);
    assert_eq!(all(&g), before);
    let made = act(&mut p, "scene.new", json!({ "name": "yard" }));
    assert_eq!(made.more["files"], json!(["scenes/yard.toml"]));
    let mut says = |name: &str| no(&mut p, "scene.new", json!({ "name": name }));
    assert!(says("mill").contains("There is already a scene called mill"));
    assert!(says("The Yard").contains("only small letters"));
    p.save().unwrap();
    assert_eq!(g.read("scripts/yard.luau"), "return {}\n");
}
