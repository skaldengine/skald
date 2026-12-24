//! Reden und Benutzen in einem flachen Bild: das Gesprächsfenster und das Bauteil `use`.
#[allow(dead_code)]
mod hilfe;

use hilfe::{game, puppe, run};
use skald_core::script::Game;

const SCENE: &str = "[canvas]\ngravity = 0
[[entity]]\nname = \"hero\"\nsprite = \"person\"\npos = [0, 0]
[[entity]]\nname = \"wren\"\nsprite = \"person\"\npos = [0, 1.4]\nparts.use = { text = \"Talk\" }
[[entity]]\nname = \"chest\"\nsprite = \"person\"\npos = [0, -1.2]\nparts.use = { text = \"Open\" }\n";
const PERSON: &str = "image = \"doll\"\ncell = [4, 4]\n[clip.idle]\nframes = \"0\"\n";
const CAST: &str = "[Wren]\nname = \"Wren\"\nentity = \"wren\"\npitch = 1.4\n[Hero]\nplayer = true\nentity = \"hero\"\n";
const TALK: &str = "== start\nWren: The lamp went out, and nobody saw who took it.\n+ I will look.\n    -> end\n";

fn play(name: &str, script: &str) -> (Game, skald_core::assets::Assets) {
    let a = game(
        name,
        &[
            ("scenes/s.toml", SCENE),
            ("scripts/s.luau", script),
            ("sprites/person.toml", PERSON),
            ("dialogue/cast.toml", CAST),
            ("dialogue/wren.talk", TALK),
        ],
    );
    puppe::doll(&a);
    let g = Game::new(&a, "s", Default::default()).unwrap();
    (g, a)
}

#[test]
fn a_line_waits_until_it_is_written_and_read() {
    let s = "D, B = require('skald/dialogue'), require('skald/dialogue/box')
        shown = 0
        local build = B.build
        function B.build(l) shown = l.at return build(l) end
        function start() D.start('wren') end
        on('talk_end', function() over = true end)";
    let (mut g, a) = play("rolle_fenster", s);
    let is = |g: &mut Game, code: &str| g.eval(&format!("return {code}")).unwrap();
    run(&mut g, &a, 20);
    // Eine Taste zeigt erst den Rest der Zeile, sie bleibt stehen
    assert_eq!(is(&mut g, "D.active and #D.choices() == 0"), "true");
    g.eval("D.next()").unwrap();
    run(&mut g, &a, 600);
    assert_eq!(is(&mut g, "D.active and #D.choices() == 0"), "true");
    g.eval("D.next()").unwrap();
    run(&mut g, &a, 4);
    assert_eq!(is(&mut g, "D.choices()[1]"), "\"I will look.\"");
    g.eval("D.choose(1)").unwrap();
    run(&mut g, &a, 30);
    assert_eq!(is(&mut g, "over, D.active"), "true false");
}

#[test]
fn whom_the_hero_looks_at_offers_itself() {
    let s = "local hero = require('skald/topdown').new(world:find('hero'))
        parts = require('skald/parts')
        used = {}
        on('used', function(e) table.insert(used, e.who.name) end)
        way = v2(0, 0)
        function tick(dt) hero:step(dt, { x = way.x, y = way.y }) end
        function press() input = setmetatable({}, { __index = input }) end";
    let (mut g, a) = play("rolle_benutzen", s);
    run(&mut g, &a, 2);
    // Wer nach unten schaut, meint die Truhe, obwohl beide nah sind
    let near = |g: &mut Game| g.eval("return parts.of('chest', 'use').near, parts.of('wren', 'use').near").unwrap();
    assert_eq!(near(&mut g), "true false");
    g.eval("way = v2(0, 1)").unwrap();
    run(&mut g, &a, 3);
    assert_eq!(near(&mut g), "false true");
    g.eval("way = v2(0, 0) require('skald/who').of(world:find('hero')).still = true").unwrap();
    run(&mut g, &a, 2);
    assert_eq!(near(&mut g), "false false");
}
