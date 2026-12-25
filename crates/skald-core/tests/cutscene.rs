mod support;

use skald_core::{assets::Assets, script::Game};
use support::{game, run};

const SCENE: &str = "
[[entity]]
name = \"post\"
pos = [4, 0, 0]
[[entity]]
name = \"lamp\"
pos = [1, 2, 3]
";
const CUT: &str = "
[[track]]
kind = \"actor\"
who = \"lamp\"
key = [{ t = 0, on = \"post\", offset = [0, 1, 0] }]
";

fn play(name: &str) -> (Game, Assets) {
    let script = "X = require('skald/cutscene')";
    let files = [
        ("scenes/s.toml", SCENE),
        ("scripts/s.luau", script),
        ("cutscenes/hang.toml", CUT),
        ("cutscenes/empty.toml", ""),
    ];
    let a = game(name, &files);
    (Game::new(&a, "s", Default::default()).unwrap(), a)
}

#[test]
fn undoing_a_scene_lets_go_of_what_it_attached() {
    let (mut g, a) = play("cut_undo");
    let hangs = |g: &Game| {
        let w = g.world.borrow();
        w.entities.iter().find(|e| e.name == "lamp").unwrap().attach.is_some()
    };
    g.eval("go(function() X.again('hang') end)").unwrap();
    run(&mut g, &a, 5);
    assert!(hangs(&g));
    g.eval("go(function() X.again('empty') end)").unwrap();
    run(&mut g, &a, 5);
    assert!(!hangs(&g));
    assert_eq!(g.eval("return world:find('lamp').pos.x").unwrap(), "1");
}

#[test]
fn data_sees_text_that_is_not_saved() {
    let (mut g, a) = play("cut_data");
    let read = |g: &mut Game| g.eval("return data('numbers').waves").unwrap();
    std::fs::write(a.game.join("numbers.toml"), "waves = 3").unwrap();
    assert_eq!(read(&mut g), "3");
    a.unsaved.replace([("numbers.toml".to_string(), "waves = 5".into())].into());
    assert_eq!(read(&mut g), "5");
    a.unsaved.replace(Default::default());
    assert_eq!(read(&mut g), "3");
}
