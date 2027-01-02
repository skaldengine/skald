mod support;

use skald_asset::MeshInfo;
use skald_core::{assets::Assets, files::Workspace, script::Game};
use std::{collections::HashSet, sync::Arc};
use support::{game, place, run};

const SCENE: &str = "land = \"l\"\n[env]\nfog = 0.1\n[env.glare]\n[camera]\npos = [0, 9, 0]\n[[entity]]\n\
    name = \"box\"\npos = [8, 5.3, 8]\nmass = 9\ncollider = { shape = \"box\", size = [0.3, 0.3, 0.3] }\n";
const LAND: &str = "size = 256\nseed = 1\nbase = 5\n[[ground]]\nname = \"soil\"\nmaterial = {}\n\
    [[biome]]\nfile = \"wood\"\n";
const WOOD: &str = "[[plant]]\nname = \"pine\"\nmodels = [\"pine\"]\nspacing = 5\ncollide = 0.3\nfar = 900\n";
const TRUNKS: &str = "local all = {}
for x = -20, 36, 0.25 do for z = -20, 36, 0.25 do
    local h = world:ray(v3(x, 60, z), v3(0, -1, 0), 100)
    if h and h.plant then all[tostring(h.plant)] = true end
end end
local names = {}
for n in all do table.insert(names, n) end
table.sort(names)
return table.concat(names, ' ')";

fn begun(name: &str, script: &str) -> (Assets, Game) {
    let files =
        [("lands/l.toml", LAND), ("biomes/wood.toml", WOOD), ("scenes/s.toml", SCENE), ("scripts/s.luau", script)];
    let a = known(game(name, &files));
    let mut g = Game::new(&a, "s", Default::default()).unwrap();
    run(&mut g, &a, 5);
    (a, g)
}
fn known(mut a: Assets) -> Assets {
    for m in ["pine", "fir"] {
        a.models.insert(m.into(), Arc::new(MeshInfo::default()));
    }
    a
}
fn anew(name: &str) -> (Assets, Game) {
    let a = known(Assets::open(&Workspace::flat(place(name)), "t").unwrap());
    let mut g = Game::new(&a, "s", Default::default()).unwrap();
    run(&mut g, &a, 5);
    (a, g)
}
fn write(name: &str, file: &str, text: impl AsRef<str>) {
    std::fs::write(place(name).join("games/t").join(file), text.as_ref()).unwrap();
}
fn env(g: &Game) -> (String, String, Vec<String>) {
    let mut w = g.world.borrow_mut();
    let things = w.entities.iter().map(|e| format!("{} {:?} {:?}", e.id, e.name, w.whence(e))).collect();
    (format!("{:?}", w.env()), format!("{:?}", w.kept(true).get("_here").map(|h| h["env"].clone())), things)
}
type Grown = (Vec<(u64, String)>, Vec<f32>, Vec<String>, Vec<String>, f32);
fn wood(g: &Game) -> Grown {
    let w = g.world.borrow();
    let c = &w.scape.as_ref().unwrap().country;
    let half = glam::Vec2::splat(128.0);
    let all = c.flora.plants(&c.land, -half, half, 0.0, &HashSet::new());
    let plants = all.iter().map(|p| (p.id, format!("{:?} {} {}", p.pos, p.scale, p.yaw))).collect();
    (plants, c.land.maps.cover.v.clone(), w.scene.grown.clone(), w.scene.firm.clone(), w.ground(3.0, 4.0))
}

#[test]
fn a_new_environment_goes_into_the_running_world() {
    let (a, mut g) = begun("quick_env", "");
    let renewed = |g: &Game| g.world.borrow_mut().renew_env(&a).unwrap();
    g.eval("world:env_pin('fog', 0.7)").unwrap();
    write("quick_env", "scenes/s.toml", SCENE.replace("0.1", "0.3"));
    let frames = g.replay.frames.len();
    assert!(renewed(&g));
    assert_eq!(env(&g), env(&anew("quick_env").1));
    assert_eq!((g.world.borrow().env().fog, g.replay.frames.len()), (0.3, frames));
    write("quick_env", "scenes/s.toml", SCENE.replace("0.1", "0.4"));
    assert!(renewed(&g), "a second time");
    assert_eq!(env(&g), env(&anew("quick_env").1));
    for other in [SCENE.replace("9, 0]", "8, 0]"), SCENE.replace("fog = 0.1", "fog = 0.1\nwind = 2")] {
        write("quick_env", "scenes/s.toml", other);
        assert!(!renewed(&g), "that needs a new world");
    }
    assert_eq!(g.world.borrow().env().fog, 0.4);
}
#[test]
fn what_a_script_writes_stays_and_the_rest_comes_from_the_file() {
    let scene = SCENE.replace(
        "fog = 0.1",
        "fog = 0.1\nwind = 1.0\nexposure = 1.5\ngrade = { vibrance = 0.1, temperature = 6000.0 }",
    );
    let script = "world.env.wind = 0.5
        local seen = world.env.exposure
        on_tick(function() world.env.grade = { temperature = 5000 } end)";
    let name = "quick_written";
    begun(name, script);
    write(name, "scenes/s.toml", &scene);
    let (a, g) = anew(name);
    for (from, to) in [("fog = 0.1", "fog = 0.3"), ("vibrance = 0.1", "vibrance = 0.2")] {
        write(name, "scenes/s.toml", scene.replace(from, to));
        assert!(g.world.borrow_mut().renew_env(&a).unwrap(), "{to}");
        assert_eq!(env(&g), env(&anew(name).1), "{to}");
        assert_eq!((g.world.borrow().env().wind, g.world.borrow().env().grade.temperature), (0.5, 5000.0));
    }
    let g = anew(name).1;
    for (from, to) in [("wind = 1.0", "wind = 2.0"), ("6000.0", "7000.0"), ("exposure = 1.5", "exposure = 1.0")] {
        write(name, "scenes/s.toml", scene.replace("vibrance = 0.1", "vibrance = 0.2").replace(from, to));
        assert!(!g.world.borrow_mut().renew_env(&a).unwrap(), "{to}");
    }
}
#[test]
fn new_numbers_of_a_ground_leave_the_land_as_it_is() {
    let land = LAND.replace("material = {}", "material = { set = \"clay\", tint = [1, 1, 1], uv = false }");
    let name = "quick_tint";
    begun(name, "");
    write(name, "lands/l.toml", &land);
    let (a, g) = anew(name);
    let stands = |f: &str| g.world.borrow().stands_on(&a, &[f]).unwrap();
    let before = a.land("l").unwrap();
    write(name, "lands/l.toml", land.replace("tint = [1, 1, 1]", "tint = [1, 0.5, 0.25], rough = 0.7"));
    assert!(stands("lands/l.toml") && Arc::ptr_eq(&a.land("l").unwrap(), &before));
    let soil = a.materials().unwrap().into_iter().find(|m| m.0 == "land_l_soil").unwrap().1;
    assert_eq!((soil.a.tint, soil.a.rough), ([1.0, 0.5, 0.25], 0.7));
    assert!(!stands("lands/m.toml") && !stands("scenes/s.toml"), "another file");
    for (from, to) in [("clay", "sand"), ("uv = false", "uv = true"), ("base = 5", "base = 6")] {
        write(name, "lands/l.toml", land.replace(from, to));
        assert!(!stands("lands/l.toml"), "{to}");
    }
    write(name, "lands/l.toml", land.replace("uv = false }", "uv = false }\ngrip = 0.5"));
    assert!(!stands("lands/l.toml"), "the grip is for tyres, not for the picture");
}
#[test]
fn a_script_that_asks_for_the_environment_needs_a_new_world() {
    for (k, script) in ["local f = world.env.fog", "world.env.fog = 0.5", "world:env_here('fog')"].iter().enumerate() {
        let name = format!("quick_asked_{k}");
        let (a, g) = begun(&name, script);
        write(&name, "scenes/s.toml", SCENE.replace("0.1", "0.3"));
        assert!(!g.world.borrow_mut().renew_env(&a).unwrap(), "{script}");
    }
}
#[test]
fn new_plants_grow_in_the_running_world_as_after_a_fresh_start() {
    let (a, mut g) = begun("quick_wood", "");
    let old = (wood(&g), g.eval(TRUNKS).unwrap());
    assert!(!old.1.is_empty(), "there are trunks around the box");
    let more = WOOD.replace("spacing = 5", "spacing = 4").replace("[\"pine\"]", "[\"pine\", \"fir\"]");
    for text in [&more[..], "", WOOD] {
        write("quick_wood", "biomes/wood.toml", text);
        assert!(g.world.borrow_mut().replant(&a).unwrap());
        run(&mut g, &a, 1);
        let mut fresh = anew("quick_wood").1;
        assert!(wood(&g) == wood(&fresh), "the same plants");
        assert_eq!(g.eval(TRUNKS).unwrap(), fresh.eval(TRUNKS).unwrap());
        assert_eq!(wood(&g) == old.0, text == WOOD);
    }
    assert_eq!(a.land_reads().parsed, 1);
}
#[test]
fn what_hangs_on_the_plants_or_a_new_ground_needs_a_new_world() {
    let more = WOOD.replace("spacing = 5", "spacing = 4");
    let (a, g) = begun("quick_plants", "world:plants(v3(0, 5, 0), 20)");
    write("quick_plants", "biomes/wood.toml", &more);
    assert!(!g.world.borrow_mut().replant(&a).unwrap(), "a script has asked for plants");

    let (a, g) = begun("quick_ground", "");
    write("quick_ground", "biomes/wood.toml", &more);
    write("quick_ground", "lands/l.toml", LAND.replace("base = 5", "base = 6"));
    assert!(!g.world.borrow_mut().replant(&a).unwrap(), "another height");

    let shy = LAND
        .replace("[[biome]]", "[[ground]]\nname = \"moss\"\nmaterial = {}\nwhere = { cover = [0.5, 1] }\n[[biome]]");
    write("quick_ground", "lands/l.toml", &shy);
    write("quick_ground", "biomes/wood.toml", WOOD);
    let (a, g) = anew("quick_ground");
    write("quick_ground", "biomes/wood.toml", &more);
    assert!(!g.world.borrow_mut().replant(&a).unwrap(), "a ground that lies under trees");
}
#[test]
fn a_replay_that_is_stopped_tells_how_far_it_came() {
    let (a, g) = begun("quick_replay", "");
    let e = g.resimulate(&a, 5, std::time::Duration::ZERO).err().unwrap();
    let long = e.downcast_ref::<skald_core::script::TooLong>().unwrap();
    assert_eq!((long.frames, g.frames_to_replay()), (0, 5));
}

const ROOM: &str = "[env]\nfog = 0.1\n[sky]\ntime = 8.0\n[camera]\npos = [0, 9, 0]\n\
    [[entity]]\nname = \"lamp\"\npos = [4, 2, 1]\nlight = { power = 20.0 }\n\
    [[entity]]\npos = [9, 0, 3]\ntint = [1, 1, 1, 0.5]\nfire = { power = 24.0 }\n\
    [[entity]]\nname = \"box\"\npos = [8, 0.3, 8]\nglow = 0.5\n\
    collider = { shape = \"box\", size = [0.3, 0.3, 0.3] }\n";
const MORE: &str = "[[entity]]\nname = \"far\"\npos = [1, 1, 1]\nlight = { power = 2.0 }\n";

fn room(name: &str, script: &str) -> (Assets, Game) {
    let files = [("scenes/s.toml", ROOM), ("scenes/s/more.toml", MORE), ("scripts/s.luau", script)];
    let a = known(game(name, &files));
    let mut g = Game::new(&a, "s", Default::default()).unwrap();
    run(&mut g, &a, 5);
    (a, g)
}
fn all(g: &Game) -> Vec<String> {
    let mut w = g.world.borrow_mut();
    let one = |e: &skald_core::world::Entity| {
        let look = (e.tint, e.glow, e.snow, &e.light, &e.fire);
        format!("{} {:?} {:?} {look:?} {:?}", e.id, e.name, (e.pos, e.rot, e.scale), w.whence(e))
    };
    let mut all: Vec<String> = w.entities.iter().map(one).collect();
    all.extend([format!("{:?}", w.env()), format!("{:?}", w.scene.sky), format!("{:?}", w.kept(true))]);
    all
}
fn renewed(a: &Assets, g: &Game) -> Option<skald_core::world::Former> {
    g.world.borrow_mut().renew_things(a, &|id| g.script.has_given(id)).unwrap()
}
#[test]
fn what_one_sees_of_a_thing_and_the_sky_go_into_the_running_world() {
    let name = "quick_things";
    let (a, g) = room(name, "");
    let changes = [
        ("time = 8.0", "time = 19.4"),
        ("power = 20.0", "power = 5.0, color = [1, 0, 0]"),
        ("pos = [4, 2, 1]", "pos = [1, 2, 4]"),
        ("pos = [9, 0, 3]", "pos = [2, 0, 3]\nrot = [90, 0, 0]\nscale = 2"),
        ("[1, 1, 1, 0.5]", "[1, 0.5, 0, 1]\nglow = 2.0"),
        ("power = 24.0", "power = 3.0, tint = [0.1, 0.5, 1]"),
        ("glow = 0.5", "glow = 1.5"),
    ];
    for (from, to) in changes {
        write(name, "scenes/s.toml", ROOM.replace(from, to));
        assert!(renewed(&a, &g).is_some(), "{to}: {:?}", g.world.borrow_mut().why_anew());
        assert_eq!(all(&g), all(&anew(name).1), "{to}");
        let back = g.resimulate(&a, 5, std::time::Duration::MAX).unwrap();
        assert_eq!(all(&g), all(&back), "{to}, after going back");
    }
    write(name, "scenes/s/more.toml", MORE.replace("2.0", "7.0"));
    let mut former = renewed(&a, &g).unwrap();
    let new = all(&g);
    assert_eq!(new, all(&anew(name).1));
    let power = |g: &Game| {
        let w = g.world.borrow();
        w.get(w.find("far").unwrap()).unwrap().light.as_ref().unwrap().power
    };
    g.world.borrow_mut().trade_looks(&mut former);
    assert_eq!(power(&g), Some(2.0), "as it was, for the picture before");
    g.world.borrow_mut().trade_looks(&mut former);
    assert_eq!((power(&g), all(&g)), (Some(7.0), new));
}
#[test]
fn a_day_that_runs_and_wet_ground_take_a_new_hour() {
    for (k, script) in ["", "local w = world.weather.wet"].into_iter().enumerate() {
        let name = format!("quick_day_{k}");
        room(&name, "");
        write(&name, "scripts/s.luau", script);
        let day = ROOM.replace("time = 8.0", "time = 8.0\nspeed = 60.0\n[weather]\nstate = \"rain\"");
        write(&name, "scenes/s.toml", &day);
        let (a, g) = anew(&name);
        write(&name, "scenes/s.toml", day.replace("time = 8.0", "time = 23.95"));
        assert_eq!(renewed(&a, &g).is_some(), k == 0, "{script}");
        let hour = |g: &Game| g.world.borrow().scene.sky.as_ref().unwrap().time;
        if k == 0 {
            let back = g.resimulate(&a, 5, std::time::Duration::MAX).unwrap();
            assert!((hour(&g) - hour(&back)).abs() < 1e-4 && hour(&g) < 1.0, "{} {}", hour(&g), hour(&back));
        }
    }
}
#[test]
fn what_a_script_or_the_physics_hold_needs_a_new_world() {
    let (light, place) = (("power = 20.0", "power = 5.0"), ("pos = [4, 2, 1]", "pos = [1, 2, 4]"));
    let time = ("time = 8.0", "time = 19.4");
    let cases = [
        ("local l = world:find('lamp')", light, time),
        ("local t = world.sky.time", time, light),
        ("world.sky.time = 9", time, light),
        ("world:near(v3(0, 0, 0), 50, 'mill')", place, light),
        ("", ("time = 8.0", "time = 7.0\nspeed = 2.0"), light),
        ("", ("pos = [8, 0.3, 8]", "pos = [7, 0.3, 8]"), light),
        ("", ("[0.3, 0.3, 0.3]", "[0.3, 0.4, 0.3]"), place),
        ("", ("[camera]", "[[light]]\npos = [0, 3, 0]\n[camera]"), time),
        ("", ("name = \"lamp\"", "name = \"lantern\""), time),
    ];
    for (k, (script, bad, good)) in cases.into_iter().enumerate() {
        let name = format!("quick_held_{k}");
        let (a, g) = room(&name, script);
        let before = all(&g);
        write(&name, "scenes/s.toml", ROOM.replace(bad.0, bad.1));
        assert!(renewed(&a, &g).is_none(), "{script}: {}", bad.1);
        assert!(g.world.borrow_mut().why_anew().is_some(), "{script}: the log says why");
        assert_eq!(all(&g), before, "{script}: nothing has changed halfway");
        write(&name, "scenes/s.toml", ROOM.replace(good.0, good.1));
        assert!(renewed(&a, &g).is_some(), "{script}: {}", good.1);
    }
}
#[test]
fn a_game_that_has_gone_on_can_show_an_earlier_moment() {
    let (a, mut g) = room("quick_earlier", "");
    g.eval("world:find('box').glow = 3").unwrap();
    let (then, at) = (all(&g), [g.replay.frames.len(), g.replay.evals.len()]);
    g.eval("world:find('lamp').pos = v3(7, 2, 3)").unwrap();
    run(&mut g, &a, 10);
    let (now, later) = (all(&g), [g.replay.frames.len(), g.replay.evals.len()]);
    assert_ne!(then, now);
    let old = g.as_it_was(&a, at, std::time::Duration::MAX).unwrap();
    assert_eq!(all(&old), then);
    assert_eq!((all(&g), [g.replay.frames.len(), g.replay.evals.len()]), (now, later), "the game itself goes on");
    assert!(g.as_it_was(&a, [later[0] + 1, 0], std::time::Duration::MAX).is_err());
}
