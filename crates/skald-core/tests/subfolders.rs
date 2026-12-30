mod support;

use skald_core::{assets::Assets, scene::SceneDesc, script::Game};
use support::{game, run};

const WORLD: &str = "[camera]\npos = [0, 2, 0]\n[[zone]]\nscene = \"regions/north\"\npos = [0, 0, -40]\n\
                     size = [20, 20]\nnear = 60\n";
const NORTH: &str = "[[entity]]\nname = \"well\"\ncollider = { shape = \"box\", size = [1, 1, 1] }\n";
const MILL: &str = "[[entity]]\nname = \"mill\"\nmodel = \"houses/mill\"\n";

fn why(a: &Assets, scene: &str) -> String {
    format!("{:#}", SceneDesc::load(a, scene).err().unwrap())
}

#[test]
fn a_region_in_a_folder_comes_like_any_other() {
    let files =
        [("scenes/s.toml", WORLD), ("scenes/regions/north.toml", NORTH), ("scripts/s.luau", "function tick() end")];
    let a = game("region", &files);
    let mut g = Game::new(&a, "s", Default::default()).unwrap();
    run(&mut g, &a, 2);
    assert_eq!(g.eval("return world:find('well') ~= nil").unwrap(), "true");
    assert_eq!(a.list("scenes", "toml"), ["regions/north", "s"]);
    assert_eq!(a.played(), ["s"]);
}
#[test]
fn what_only_a_region_in_a_folder_uses_is_cooked_and_built_along() {
    let raw = [("models/houses/mill.skraw", ""), ("scripts/s.luau", "")];
    let a = game("region_needs", &[raw[0], raw[1], ("scenes/s.toml", WORLD), ("scenes/regions/north.toml", MILL)]);
    assert!(a.all_models().unwrap().contains("houses/mill"));
    let lone = game("region_alone", &[raw[0], raw[1], ("scenes/s.toml", ""), ("scenes/regions/north.toml", MILL)]);
    assert_eq!(lone.played(), ["regions/north", "s"]);
}
#[test]
fn a_name_without_its_folder_says_what_to_write() {
    let world = WORLD.replace("regions/north", "north");
    let files = [
        ("scenes/s.toml", world.as_str()),
        ("scenes/regions/north.toml", NORTH),
        ("scenes/old/north.toml", NORTH),
        ("scenes/town.toml", "[[entity]]\nname = \"barn\"\nmodel = \"barn\"\n"),
        ("scenes/town/walls.toml", ""),
        ("models/houses/barn.skraw", ""),
        ("models/yard/barn.skraw", ""),
    ];
    let a = game("region_names", &files);
    let told = why(&a, "s");
    assert!(told.contains("write 'old/north' or 'regions/north'"), "{told}");
    let told = why(&a, "town/walls");
    assert!(told.contains("scenes/town/walls.toml is a part of the scene 'town'"), "{told}");
    let told = a.lacks(&["barn".to_string()].into()).unwrap().join("\n");
    assert!(told.contains("model 'barn'") && told.contains("write 'houses/barn' or 'yard/barn'"), "{told}");
}
