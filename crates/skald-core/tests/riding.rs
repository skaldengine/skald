#[allow(dead_code)]
#[path = "steps/support.rs"]
mod man;
#[allow(dead_code)]
mod support;

use skald_asset::MeshInfo;
use skald_core::{assets::Assets, script::Game};
use std::sync::Arc;
use support::{game, horse, run};

const MAN: &str = "model = \"man\"\nanims = \"a\"\nidle = \"stands\"\nradius = 0.3\nheight = 1.8\naccel = 60\n";
const POSE: &str = "[stands]\nloop = true\nkey = [{ t = 0, hips = [0, -0.02, 0] }, { t = 2 }]\n";
const WORM: &str =
    "model = \"worm\"\nbody = \"spine\"\nradius = 0.4\nheight = 0.8\n[seat]\nbone = \"spine_1\"\nat = [0, 0.4, 0]\n";
const SCENE: &str = r#"
[[entity]]
pos = [0, -0.5, 0]
collider = { shape = "box", size = [300, 0.5, 300] }
[[entity]]
name = "horse"
character = "horse"
pos = [0, 0, 0]
[[entity]]
name = "held"
character = "man"
pos = [-1.4, 0, 0]
"#;
const SCRIPT: &str = r#"
local mount = require("skald/mount")
held, horse = world:find("held"), world:find("horse")
h = mount.new(horse)
heard, top, way, how = {}, 0, v3(), {}
on("ride", function(ev) heard[ev.what] = (heard[ev.what] or 0) + 1 end)
function tick(dt)
    if held.mounted and not loose then h:go(way, dt, how) end
    how.jump = nil
    top = math.max(top, horse.pos.y)
end
"#;

fn world(name: &str, more: &str) -> (Game, Assets) {
    let scene = format!("{SCENE}{more}");
    let files = [
        ("scenes/s.toml", &*scene),
        ("scripts/s.luau", SCRIPT),
        ("characters/man.toml", MAN),
        ("characters/worm.toml", WORM),
        ("characters/horse.toml", horse::WHO),
        ("anims/a.toml", POSE),
        ("anims/horse.toml", horse::REST),
    ];
    let mut a = game(&format!("riding_{name}"), &files);
    horse::bring(&mut a);
    let mut m = MeshInfo::default();
    m.bones = man::bones();
    a.models.insert("man".into(), Arc::new(m));
    let g = Game::new(&a, "s", Default::default()).unwrap();
    (g, a)
}
fn ok(g: &mut Game, code: &str) {
    let got = g.eval(&format!("return {code}")).unwrap();
    let near = "return `{horse.pos} yaw {horse.yaw} speed {h.s.speed} pace {horse.pace} top {top}`";
    assert_eq!(got, "true", "{code}: {}", g.eval(near).unwrap());
}
fn say(g: &mut Game, code: &str) {
    g.eval(code).unwrap();
}

#[test]
fn a_horse_carries_its_rider_through_all_gaits() {
    let (mut g, a) = world("gang", "");
    say(&mut g, "assert(h:use(held) == 'on')");
    run(&mut g, &a, 120);
    ok(&mut g, "held.mounted == horse and held.seated == 1 and heard.on == 1");
    say(&mut g, "way = v3(0, 0, -0.4)");
    run(&mut g, &a, 120);
    ok(&mut g, "horse.pace == 'walk'");
    say(&mut g, "way = v3(0, 0, -1)");
    run(&mut g, &a, 180);
    ok(&mut g, "horse.pace == 'trot'");
    say(&mut g, "how.sprint = true");
    run(&mut g, &a, 300);
    ok(&mut g, "horse.pace == 'gallop' and h.s.speed > 11 and h.s.wind < 1");
    say(&mut g, "way = v3(-1, 0, 0)");
    run(&mut g, &a, 30);
    ok(&mut g, "horse.yaw > 1 and horse.yaw < 45");
    run(&mut g, &a, 200);
    ok(&mut g, "math.abs(wrap(horse.yaw - 90)) < 3 and horse.lead == 'left'");
    say(&mut g, "assert(h:use(held) == 'off')");
    ok(&mut g, "held.mounted == horse");
    run(&mut g, &a, 400);
    ok(&mut g, "held.mounted == nil and heard.off == 1 and dist(held.pos, horse.pos) < 3");
}
const FENCE: &str = "[[entity]]\npos = [0, 0.4, -40]\ncollider = { shape = \"box\", size = [30, 0.4, 0.1] }\n";
const WALL: &str = "[[entity]]\npos = [0, 1.5, -40]\ncollider = { shape = \"box\", size = [30, 1.5, 0.3] }\n";
#[test]
fn it_jumps_a_fence_and_refuses_a_wall() {
    let go = "h:board(held, 0); way = v3(0, 0, -1); how.sprint = true";
    let (mut g, a) = world("fence", FENCE);
    say(&mut g, go);
    run(&mut g, &a, 480);
    ok(&mut g, "horse.pos.z < -45 and top > 0.8 and heard.jump == 1 and heard.land == 1 and not heard.crash");
    ok(&mut g, "held.mounted == horse");
    let (mut g, a) = world("wall", WALL);
    say(&mut g, go);
    run(&mut g, &a, 600);
    ok(&mut g, "horse.pos.z > -39.7 and horse.pos.z < -35 and heard.refuse == 1 and not heard.jump");
    ok(&mut g, "held.mounted == horse and not heard.crash");
}
#[test]
fn it_swims_with_the_saddle_above_the_water() {
    let (mut g, a) = world("water", "[[water]]\npos = [0, 3, 0]\nsize = [200, 200]\n");
    say(&mut g, "h:board(held, 0); way = v3(0, 0, -1); how.sprint = true");
    run(&mut g, &a, 480);
    ok(&mut g, "horse.swimming and horse.pace == 'swim' and horse.pos.y > 1 and horse.pos.y < 2.6");
    ok(&mut g, "horse.pos.z < -5 and h.s.speed < 2 and horse.saddle.y > 2.3");
}
#[test]
fn a_rider_is_thrown_and_gets_up_again() {
    let (mut g, a) = world("tumble", "");
    say(&mut g, "h:board(held, 0); way = v3(0, 0, -1)");
    run(&mut g, &a, 120);
    say(&mut g, "assert(h:throw())");
    run(&mut g, &a, 2);
    ok(&mut g, "held.mounted == nil and held.down and heard.throw == 1");
    run(&mut g, &a, 480);
    ok(&mut g, "not held.down and h.s.speed == 0");
    say(&mut g, "h:board(held, 0)");
    run(&mut g, &a, 10);
    say(&mut g, "horse:fall()");
    run(&mut g, &a, 5);
    ok(&mut g, "held.down and horse.down and held.mounted == nil and h:use(held) == nil");
}
#[test]
fn it_comes_when_called_and_follows() {
    let (mut g, a) = world("call", "");
    say(&mut g, "held.pos = v3(20, 0, 25); h:call(held)");
    run(&mut g, &a, 900);
    ok(&mut g, "heard.here == 1 and dist(held.pos, horse.pos) < 4 and h.s.speed < 0.1");
    say(&mut g, "h:follow(held); held.vel = v3(2, 0, 0)");
    run(&mut g, &a, 600);
    ok(&mut g, "dist(held.pos, horse.pos) < 9 and horse.pos.x > 26");
    say(&mut g, "held.vel = v3(); held.pos = v3(-150, 0, -150); cam.pos = v3(-150, 2, -145); cam.target = held.pos");
    run(&mut g, &a, 30);
    ok(&mut g, "heard.appear == 1 and dist(held.pos, horse.pos) < 30");
}
#[test]
fn a_free_body_flies_with_its_rider() {
    let (mut g, a) = world("air", "[[entity]]\nname = \"dragon\"\ncharacter = \"worm\"\npos = [6, 1, 0]\n");
    let begin = "horse = world:find('dragon'); h = require('skald/mount').new(horse, { length = 6, wave = 0.2 }) \
                 held.pos = v3(5, 0, 1)";
    say(&mut g, begin);
    run(&mut g, &a, 5);
    say(&mut g, "assert(h:board(held, 0)); way = v3(0, 0, -1); how.up = true");
    run(&mut g, &a, 300);
    ok(&mut g, "held.mounted == horse and held.pos.y > 15 and held.pos.z < -30");
    ok(&mut g, "not h:leave()");
    say(&mut g, "way, how.up, how.down = v3(), false, true");
    run(&mut g, &a, 900);
    ok(&mut g, "h.s.speed < 0.5 and held.pos.y < 4 and h:use(held) == 'off'");
    run(&mut g, &a, 120);
    ok(&mut g, "held.mounted == nil and held.pos.y < 0.2");
}
#[test]
fn a_save_puts_the_rider_back_into_the_saddle() {
    let (mut g, a) = world("stand", "");
    say(&mut g, "h:board(held, 0); way = v3(0, 0, -1)");
    run(&mut g, &a, 120);
    say(&mut g, "way = v3(); h.trust = 0.9; emit('saving', {})");
    let store = g.world.borrow_mut().kept(true);
    let mut new = Game::new(&a, "s", store).unwrap();
    run(&mut new, &a, 2);
    ok(&mut new, "held.mounted == horse and horse.rider == held and held.seated == 1");
    ok(&mut new, "horse.pos.z < -1 and dist(held.pos, horse.pos) < 1 and h.trust > 0.85");
}
