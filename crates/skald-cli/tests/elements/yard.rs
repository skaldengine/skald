use crate::{Project, copy};
use std::path::{Path, PathBuf};

fn yard(file: &str) -> PathBuf {
    Path::new(env!("CARGO_MANIFEST_DIR")).join("tests/editor/yard").join(file)
}
fn game(name: &str) -> Project {
    let game = Project::cellar(name);
    for model in std::fs::read_to_string(yard("models.txt")).unwrap().lines() {
        std::fs::copy(game.0.join("models/cube.skraw"), game.0.join(format!("models/{model}.skraw"))).unwrap();
    }
    copy(&yard("game"), &game.0);
    game
}

#[test]
fn the_steps_for_the_pictures_of_the_yard_work() {
    game("yard").run(yard("steps.json").to_str().unwrap(), &["--scene", "yard", "--size", "1366x768"]);
}
#[test]
fn every_simple_shape_is_made_from_the_menu_and_carries_what_falls_on_it() {
    let steps = Path::new(env!("CARGO_MANIFEST_DIR")).join("tests/editor/shapes/steps.json");
    Project::new("shapes", "empty").run(steps.to_str().unwrap(), &["--scene", "start", "--size", "1366x768"]);
}
#[test]
fn what_a_script_made_is_kept_with_all_its_values() {
    game("made").run("made.json", &["--scene", "yard", "--size", "1366x768"]);
}
#[test]
fn what_a_script_changed_in_a_prefab_and_a_component_is_kept() {
    let game = game("kept");
    copy(&crate::steps("kept"), &game.0);
    game.run("kept.json", &["--scene", "kept", "--size", "1366x768"]);
}
#[test]
fn what_has_no_model_shows_a_symbol_and_its_grips() {
    let game = game("signs");
    for (file, text) in [
        ("scenes/signs.toml", include_str!("signs/scene.toml")),
        ("prefabs/torch.toml", "[root]\nlight = true\n"),
        ("scripts/signs.luau", "function start()\nend\n"),
    ] {
        std::fs::write(game.0.join(file), text.replace("\r\n", "\n")).unwrap();
    }
    game.run("signs.json", &["--scene", "signs", "--size", "1366x768"]);
}
#[test]
fn a_box_a_light_and_a_block_are_made_in_an_empty_scene() {
    let game = Project::cellar("create");
    let from = Path::new(env!("CARGO_MANIFEST_DIR")).join("tests/editor/create");
    copy(&from.join("game"), &game.0);
    let steps = from.join("steps.json");
    game.run(steps.to_str().unwrap(), &["--scene", "place", "--size", "1366x768"]);
}
