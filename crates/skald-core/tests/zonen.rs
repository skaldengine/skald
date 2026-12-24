//! Große Welten: Zonen kommen und gehen mit der Kamera.
mod hilfe;

use hilfe::{game, run};
use skald_core::{assets::Assets, script::Game};

const WORLD: &str = r#"
[camera]
pos = [0, 2, 0]
[[zone]]
scene = "dorf"
pos = [300, 5, 0]
size = [100, 100]
near = 60
[[zone]]
scene = "hof"
pos = [0, 0, -40]
size = [20, 20]
near = 60
"#;
const VILLAGE: &str = r#"
[[entity]]
name = "haus"
pos = [10, 1, 0]
collider = { shape = "box", size = [2, 1, 2] }
[[entity]]
name = "ball"
pos = [-10, 1, 0]
mass = 2
collider = { shape = "sphere", size = [0.5] }
[[light]]
pos = [0, 3, 0]
[[water]]
pos = [0, 0.5, 30]
size = [20, 20]
"#;
const SCRIPT: &str = r#"
da = { dorf = 0, hof = 0 }
on("zone", function(e) da[e.name] += if e.here then 1 else -1 end)
ziel = nil
function tick() if ziel then cam.pos = v3(math.clamp(ziel, cam.pos.x - 20, cam.pos.x + 20), 2, 0) end end
function hoehe(x, z) local h = world:ray(v3(x, 50, z), v3(0, -1, 0), 60); return h and h.pos.y end
"#;

fn world(name: &str) -> (Assets, Game) {
    let a = game(
        name,
        &[
            ("scenes/s.toml", WORLD),
            ("scenes/dorf.toml", VILLAGE),
            ("scenes/hof.toml", "[[entity]]\nname = \"brunnen\"\ncollider = { shape = \"box\", size = [1, 1, 1] }\n"),
            ("scripts/s.luau", SCRIPT),
        ],
    );
    let g = Game::new(&a, "s", Default::default()).unwrap();
    (a, g)
}
fn is(g: &mut Game, code: &str, want: &str) {
    assert_eq!(g.eval(&format!("return {code}")).unwrap(), want, "{code}");
}

#[test]
fn zones_come_and_go_with_the_camera() {
    let (a, mut g) = world("zonen");
    // In der Nähe des Anfangs steht alles sofort
    is(&mut g, "hoehe(0, -40)", "1");
    run(&mut g, &a, 1);
    is(&mut g, "da.hof", "1");
    is(&mut g, "tostring(world:zone('dorf')) .. tostring(world:find('haus'))", "falsenil");
    g.eval("ziel = 250").unwrap();
    run(&mut g, &a, 100);
    is(&mut g, "world:zone('dorf')", "false");
    run(&mut g, &a, 130);
    is(&mut g, "da.dorf .. ' ' .. da.hof", "1 0");
    is(&mut g, "hoehe(310, 0)", "7");
    // Auch Füße finden das Dach
    let roof = g.world.borrow().below(310.0, 0.0, 20.0);
    assert!((roof.y - 7.0).abs() < 1e-3 && roof.entity != 0, "{roof:?}");
    // Dort ist wieder nur der ebene Boden
    is(&mut g, "tostring(world:find('brunnen')) .. (hoehe(0, -40) < 0.01 and ' eben' or '')", "nil eben");
    is(&mut g, "world:water(300, 30).y", "5.5");
    // Lose Teile fallen dort weiter wie hier
    is(&mut g, "world:find('ball').pos.y < 5", "true");
    let n = g.world.borrow().view(&Default::default(), &Default::default()).lights.len();
    assert_eq!(n, 1);
    // Zurück: Das Dorf geht, der Hof steht wieder wie am Anfang
    g.eval("ziel = 0").unwrap();
    run(&mut g, &a, 220);
    is(&mut g, "da.dorf .. ' ' .. da.hof", "0 1");
    is(&mut g, "tostring(world:find('haus')) .. tostring(world:water(300, 30)) .. hoehe(0, -40)", "nilnil1");
}
#[test]
fn a_jump_of_the_camera_does_not_wait() {
    let (a, mut g) = world("zonensprung");
    g.eval("cam.pos = v3(300, 9, 0); cam:cut()").unwrap();
    run(&mut g, &a, 1);
    is(&mut g, "tostring(world:zone('dorf')) .. world:water(300, 30).y", "true5.5");
}
#[test]
fn names_are_unique_in_the_whole_world() {
    let files =
        [("scenes/s.toml", WORLD), ("scenes/dorf.toml", VILLAGE), ("scenes/hof.toml", VILLAGE), ("scripts/s.luau", "")];
    let e = Game::new(&game("zonennamen", &files), "s", Default::default()).err().unwrap();
    assert!(format!("{e:#}").contains("the name 'haus' is already used in scenes/dorf.toml"), "{e:#}");
}
#[test]
fn parts_of_a_zone_go_on_when_only_zones_are_remembered() {
    let info = "title = \"t\"\nstart = \"s\"\n[save]\nremember = \"zones\"\n";
    let door = "[[entity]]\nmodel = \"wurm\"\npos = [4, 1, 0]\nparts.door = { move = [0, 3, 0], secs = 0.1 }\n";
    let scene = format!("[[zone]]\nscene = \"hof\"\npos = [0, 0, -40]\nsize = [20, 20]\nnear = 60\n{door}");
    let script = "parts = require('skald/parts')\nfunction doors()\n    local out = {}\n\
                  for _, d in parts.all('door') do\n        local at = math.round(d.e.pos.y * 100)\n\
                  table.insert(out, `{math.round(d.home.z)} {d.on} {at} {d.home.y}`)\n    end\n\
                  table.sort(out)\n    return table.concat(out, ', ')\nend";
    let files =
        [("game.toml", info), ("scenes/s.toml", &scene[..]), ("scenes/hof.toml", door), ("scripts/s.luau", script)];
    let a = game("stand_teile_zone", &files);
    let mut g = Game::new(&a, "s", Default::default()).unwrap();
    g.eval("for _, d in parts.all('door') do d.on = true end").unwrap();
    run(&mut g, &a, 30);
    assert_eq!(g.eval("return doors()").unwrap(), "-40 true 400 1, 0 true 400 1");
    g.eval("world:load('s')").unwrap();
    run(&mut g, &a, 30);
    assert_eq!(g.eval("return doors()").unwrap(), "-40 true 400 1, 0 false 100 1", "after coming back");
}
