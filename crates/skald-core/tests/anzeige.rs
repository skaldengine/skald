//! Die Zeile mit den Tasten aus skald/board: was sie nennt, hängt am Gerät und an der Belegung.
#[allow(dead_code)]
mod hilfe;

use hilfe::{frame, game};
use skald_core::{input::Input, script::Game};

const SCRIPT: &str = r#"
    local board = require("skald/board")
    local keys = require("skald/board/keys")
    function names(what) return table.concat(keys.names(what), " ") end
    function draw()
        shown = board.keys({ { "move", "Walk" }, { "look", "Look around" }, { "wave", "Wave" } }, { secs = 1 })
        nothing = board.keys({ { "heavy", "Not in this game" } })
        board.press("wave", "Wave to them")
        board.press(nil, "Only words")
    end
"#;
const KEYS: &str = r#"
only = []
[[action]]
name = "wave"
keys = ["KeyE"]
pad = ["South"]
"#;

#[test]
fn keys_are_named_for_the_device_in_use() {
    let a = game("anzeige", &[("scenes/s.toml", ""), ("scripts/s.luau", SCRIPT), ("input.toml", KEYS)]);
    let mut g = Game::new(&a, "s", Default::default()).unwrap();
    let step = |g: &mut Game, pad: bool, n: usize| {
        (0..n).for_each(|_| g.tick(&a, Input { pad, ..frame() }, [1920, 1080]).unwrap());
    };
    step(&mut g, false, 2);
    g.eval("assert(names('move') == 'KeyW KeyA KeyS KeyD', names('move'))").unwrap();
    g.eval("assert(names({ 'look', 'wave' }) == 'Mouse KeyE' and shown and not nothing)").unwrap();
    step(&mut g, true, 2);
    g.eval("assert(names('sides') == 'LeftThumb' and names({ 'look', 'wave' }) == 'RightThumb South')").unwrap();
    step(&mut g, false, 90);
    g.eval("assert(shown == false)").unwrap();
}
