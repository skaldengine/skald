mod support;

use skald_core::{assets::Assets, script::Game};
use support::{game, run};

const WORLD: &str = r#"
[camera]
pos = [0, 2, 0]
[[zone]]
scene = "village"
pos = [300, 5, 0]
size = [100, 100]
near = 60
[[zone]]
scene = "yard"
pos = [0, 0, -40]
size = [20, 20]
near = 60
"#;
const VILLAGE: &str = r#"
[[entity]]
name = "house"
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
da = { village = 0, yard = 0 }
on("zone", function(e) da[e.name] += if e.here then 1 else -1 end)
goal = nil
function tick() if goal then cam.pos = v3(math.clamp(goal, cam.pos.x - 20, cam.pos.x + 20), 2, 0) end end
function hoehe(x, z) local h = world:ray(v3(x, 50, z), v3(0, -1, 0), 60); return h and h.pos.y end
"#;

fn world(name: &str) -> (Assets, Game) {
    let a = game(
        name,
        &[
            ("scenes/s.toml", WORLD),
            ("scenes/village.toml", VILLAGE),
            ("scenes/yard.toml", "[[entity]]\nname = \"well\"\ncollider = { shape = \"box\", size = [1, 1, 1] }\n"),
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
    let (a, mut g) = world("zones");
    is(&mut g, "hoehe(0, -40)", "1");
    run(&mut g, &a, 1);
    is(&mut g, "da.yard", "1");
    is(&mut g, "tostring(world:zone('village')) .. tostring(world:find('house'))", "falsenil");
    g.eval("goal = 250").unwrap();
    run(&mut g, &a, 100);
    is(&mut g, "world:zone('village')", "false");
    run(&mut g, &a, 130);
    is(&mut g, "da.village .. ' ' .. da.yard", "1 0");
    is(&mut g, "hoehe(310, 0)", "7");
    let roof = g.world.borrow().below(310.0, 0.0, 20.0);
    assert!((roof.y - 7.0).abs() < 1e-3 && roof.entity != 0, "{roof:?}");
    is(&mut g, "tostring(world:find('well')) .. (hoehe(0, -40) < 0.01 and ' eben' or '')", "nil eben");
    is(&mut g, "world:water(300, 30).y", "5.5");
    is(&mut g, "world:find('ball').pos.y < 5", "true");
    let n = g.world.borrow().view(&Default::default(), &Default::default()).lights.len();
    assert_eq!(n, 1);
    g.eval("goal = 0").unwrap();
    run(&mut g, &a, 220);
    is(&mut g, "da.village .. ' ' .. da.yard", "0 1");
    is(&mut g, "tostring(world:find('house')) .. tostring(world:water(300, 30)) .. hoehe(0, -40)", "nilnil1");
}
#[test]
fn a_jump_of_the_camera_does_not_wait() {
    let (a, mut g) = world("zone_jump");
    g.eval("cam.pos = v3(300, 9, 0); cam:cut()").unwrap();
    run(&mut g, &a, 1);
    is(&mut g, "tostring(world:zone('village')) .. world:water(300, 30).y", "true5.5");
}
#[test]
fn names_are_unique_in_the_whole_world() {
    let files = [
        ("scenes/s.toml", WORLD),
        ("scenes/village.toml", VILLAGE),
        ("scenes/yard.toml", VILLAGE),
        ("scripts/s.luau", ""),
    ];
    let e = Game::new(&game("zone_names", &files), "s", Default::default()).err().unwrap();
    assert!(format!("{e:#}").contains("the name 'house' is already used in scenes/village.toml"), "{e:#}");
}
#[test]
fn parts_of_a_zone_go_on_when_only_zones_are_remembered() {
    let info = "title = \"t\"\nstart = \"s\"\n[save]\nremember = \"zones\"\n";
    let door = "[[entity]]\nmodel = \"worm\"\npos = [4, 1, 0]\nparts.door = { move = [0, 3, 0], secs = 0.1 }\n";
    let scene = format!("[[zone]]\nscene = \"yard\"\npos = [0, 0, -40]\nsize = [20, 20]\nnear = 60\n{door}");
    let script = "parts = require('skald/parts')\nfunction doors()\n    local out = {}\n\
                  for _, d in parts.all('door') do\n        local at = math.round(d.e.pos.y * 100)\n\
                  table.insert(out, `{math.round(d.home.z)} {d.on} {at} {d.home.y}`)\n    end\n\
                  table.sort(out)\n    return table.concat(out, ', ')\nend";
    let files =
        [("game.toml", info), ("scenes/s.toml", &scene[..]), ("scenes/yard.toml", door), ("scripts/s.luau", script)];
    let a = game("stand_parts_zone", &files);
    let mut g = Game::new(&a, "s", Default::default()).unwrap();
    g.eval("for _, d in parts.all('door') do d.on = true end").unwrap();
    run(&mut g, &a, 30);
    assert_eq!(g.eval("return doors()").unwrap(), "-40 true 400 1, 0 true 400 1");
    g.eval("world:load('s')").unwrap();
    run(&mut g, &a, 30);
    assert_eq!(g.eval("return doors()").unwrap(), "-40 true 400 1, 0 false 100 1", "after coming back");
}
