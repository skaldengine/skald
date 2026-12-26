#[allow(dead_code)]
mod support;

use skald_core::{input::Input, script::Game};
use support::{frame, game};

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
touch = "Hi"
"#;

#[test]
fn keys_are_named_for_the_device_in_use() {
    let a = game("display", &[("scenes/s.toml", ""), ("scripts/s.luau", SCRIPT), ("input.toml", KEYS)]);
    let mut g = Game::new(&a, "s", Default::default()).unwrap();
    let step = |g: &mut Game, pad: bool, n: usize| {
        (0..n).for_each(|_| g.tick(&a, Input { pad, ..frame() }, [1920, 1080]).unwrap());
    };
    step(&mut g, false, 2);
    g.eval("assert(names('move') == 'KeyW KeyA KeyS KeyD', names('move'))").unwrap();
    g.eval("assert(names({ 'look', 'wave' }) == 'Mouse KeyE' and shown and not nothing)").unwrap();
    step(&mut g, true, 2);
    g.eval("assert(names('sides') == 'LeftThumb' and names({ 'look', 'wave' }) == 'RightThumb South')").unwrap();
    let thumbs = |g: &mut Game| {
        g.tick(&a, Input { touch: true, ..frame() }, [1080, 1080]).unwrap();
        g.tick(&a, Input { touch: true, ..frame() }, [1080, 1080]).unwrap();
    };
    thumbs(&mut g);
    g.eval("assert(input.touch and names('move') == '@' and names({ 'look', 'wave' }) == '@Hi')").unwrap();
    step(&mut g, false, 90);
    g.eval("assert(shown == false)").unwrap();
}
#[test]
fn what_stands_on_the_screen_stays_there_while_a_menu_is_open() {
    let script = "local board = require('skald/board')
        function draw()
            local _, low = board.place({}, 200, 50, 'bottom left')
            local _, high = board.place({}, 200, 50, 'bottom left')
            at = `{low} {high}`
        end";
    let a = game("display_paused", &[("scenes/s.toml", ""), ("scripts/s.luau", script)]);
    let mut g = Game::new(&a, "s", Default::default()).unwrap();
    g.tick(&a, frame(), [1920, 1080]).unwrap();
    let before = g.eval("return at").unwrap();
    g.eval("require('skald/menu').pause()").unwrap();
    (0..5).for_each(|_| g.tick(&a, frame(), [1920, 1080]).unwrap());
    assert_eq!(g.eval("return at").unwrap(), before);
}
#[test]
fn a_part_that_scrolls_does_not_cut_the_strokes_of_its_first_line() {
    let script = "local U = require('skald/ui')
        function draw()
            U.draw(U.scroll({ w = 300, h = 200, U.text('NEEDED', 'caption') }), { anchor = 'top left', margin = 100 })
        end";
    let a = game("display_scroll", &[("scenes/s.toml", ""), ("scripts/s.luau", script)]);
    let mut g = Game::new(&a, "s", Default::default()).unwrap();
    g.tick(&a, frame(), [1920, 1080]).unwrap();
    let w = g.world.borrow();
    let mut v = w.view(&Default::default(), &Default::default());
    w.ui.hand_over(&mut v, [0.0, 0.0, 1920.0, 1080.0], 0);
    let clips: Vec<_> = v.frames.iter().map(|f| f.clip).filter(|c| c[2] < 1920.0).collect();
    assert_eq!(clips.len(), 1, "{clips:?}");
    let [left, top, right, bottom] = clips[0];
    assert!(left <= 98.0 && top <= 98.0 && right >= 402.0 && bottom >= 302.0, "{clips:?}");
}
