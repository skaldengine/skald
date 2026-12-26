mod support;

use glam::Vec3;
use skald_core::{
    assets::Assets,
    scene::SceneDesc,
    script::Game,
    world::{Mount, Seam, World},
};
use support::{game, puppet, run};

fn begin(name: &str, scene: &str, more: &[(&str, &str)]) -> (Assets, Game) {
    let files = [&[("scenes/s.toml", scene), ("scripts/s.luau", "")][..], more].concat();
    let a = game(name, &files);
    let g = Game::new(&a, "s", Default::default()).unwrap();
    (a, g)
}
#[test]
fn a_row_burns_and_floats_like_a_single_thing() {
    let rows = |k: &str| format!("[[place]]\n{k}\nrows = \"\"\"\n0 0 0\n5 0 0\n\"\"\"\n");
    let fires = rows("model = \"worm\"\neffect = \"campfire\"");
    let (a, mut g) = begin("ways_rows", &format!("{fires}{}", rows("model = \"worm\"\nboat = {}")), &[]);
    run(&mut g, &a, 2);
    let w = g.world.borrow();
    assert_eq!(w.fx.sources.len(), 2);
    assert_eq!(w.entities.iter().filter(|e| e.boat.is_some()).count(), 2);
}
#[test]
fn a_thing_of_the_scene_that_is_saved_comes_back_once() {
    let (a, mut g) = begin("ways_stand", "[[entity]]\nname = \"chest\"\nsave = true\nlight = {}\n", &[]);
    g.eval("world:find('chest').pos = v3(3, 0, 0)").unwrap();
    run(&mut g, &a, 2);
    let store = g.world.borrow_mut().kept(true);
    let g = Game::new(&a, "s", store).unwrap();
    let at: Vec<f32> = g.world.borrow().entities.iter().map(|e| e.pos.x).collect();
    assert_eq!(at, [3.0]);
}
#[test]
fn a_prefab_from_a_script_brings_its_ropes_and_rooms() {
    let lantern = "[[entity]]\nname = \"lamp\"\npos = [0, 2, 0]\nmass = 4\ncollider = { shape = \"sphere\", \
                   size = [0.1] }\n[[joint]]\nname = \"line\"\nkind = \"rope\"\na = \"lamp\"\nto = [0, 4, 0]\n\
                   [[volume]]\nname = \"warm\"\npos = [0, 2, 0]\nsize = [1, 1, 1]\n";
    let script = "function start()\n first = world:spawn{ prefab = 'lantern' }\n\
                  second = world:spawn{ prefab = 'lantern', pos = v3(10, 0, 0) }\nend\n";
    let more = [("prefabs/lantern.toml", lantern), ("scripts/s.luau", script)];
    let (a, mut g) = begin("ways_prefab", "preload = [\"lantern\"]\n", &more);
    run(&mut g, &a, 90);
    let lamps = |g: &Game| -> Vec<Vec3> {
        g.world.borrow().entities.iter().filter(|e| e.name == "lamp").map(|e| e.pos).collect()
    };
    let rooms = |g: &Game| -> Vec<f32> { g.world.borrow().yard.volumes.iter().map(|v| v.desc.pos.x).collect() };
    let at = lamps(&g);
    assert!(at.len() == 2 && at.iter().all(|p| (p.y - 2.0).abs() < 0.1), "one of the lamps fell: {at:?}");
    assert_eq!(rooms(&g), [0.0, 10.0]);
    g.eval("second.pos = v3(10.5, 0, 0)").unwrap();
    run(&mut g, &a, 2);
    assert_eq!(rooms(&g), [0.0, 10.5]);
    g.eval("second:remove()").unwrap();
    run(&mut g, &a, 120);
    assert_eq!(rooms(&g), [0.0]);
    let at = lamps(&g);
    assert!(at.len() == 2 && (at[0].y - 2.0).abs() < 0.1 && at[1].y < 1.0, "{at:?}");
}
#[test]
fn a_zone_takes_along_what_its_things_point_at() {
    let court = "[[entity]]\nname = \"lamp\"\nlight = { kind = \"spot\", target = [1, 0, 0] }\n\
               [[entity]]\nname = \"vine\"\ncharacter = \"vine\"\npos = [0, 3, 0]\nrope = { length = 2 }\n\
               [[entity]]\nname = \"bridge\"\npos = [5, 3, 0]\ncharacter = \"vine\"\nrope = { end = [8, 3, 0] }\n";
    let zone = "[camera]\npos = [0, 2, 0]\n[[zone]]\nscene = \"yard\"\npos = [0, 0, -40]\nsize = [20, 20]\nnear = 60\n";
    let vine = "model = \"worm\"\nbody = \"spine\"\nidle = \"calm\"\nradius = 0.3\nheight = 1\n";
    let (_, g) = begin("ways_zone", zone, &[("scenes/yard.toml", court), ("characters/vine.toml", vine)]);
    let w = g.world.borrow();
    let of = |n: &str| w.get(w.find(n).unwrap()).unwrap();
    assert_eq!(of("lamp").light.as_ref().unwrap().target, Some(Vec3::new(1.0, 0.0, -40.0)));
    let near = |p: Vec3, x: f32, y: f32| assert!(p.distance(Vec3::new(x, y, -40.0)) < 0.5, "{p}");
    let (vine, bridge) = (of("vine").rope.as_ref().unwrap(), of("bridge").rope.as_ref().unwrap());
    near(vine.p[0], 0.0, 3.0);
    near(*bridge.p.last().unwrap(), 8.0, 3.0);
    near(bridge.desc.end.unwrap(), 8.0, 3.0);
}
#[test]
fn a_locked_door_that_is_gone_stops_nobody() {
    let cube = |x: f32, y: f32, size: &str| {
        format!("[[entity]]\npos = [{x}, {y}, 0]\ncollider = {{ shape = \"box\", size = [{size}] }}\n")
    };
    let walls = [cube(-20.5, 1.0, "19.5, 1, 0.1"), cube(20.5, 1.0, "19.5, 1, 0.1")].concat();
    let door = cube(0.0, 1.0, "1, 1, 0.05").replace("pos", "name = \"door\"\npos");
    let scene = format!(
        "[nav]\ncell = 0.25\narea = [-6, -6, 6, 6]\n{walls}{door}[[nav.door]]\nname = \"door\"\nlocked = true\n"
    );
    let (a, mut g) = begin("ways_door", &scene, &[]);
    let ways = "local a, b = v3(0, 0, 3), v3(0, 0, -3) local _, wall = nav:walk(a, b)
        return nav:path(a, b).whole, wall, nav:next(a, b).z < -2";
    run(&mut g, &a, 2);
    assert_eq!(g.eval(ways).unwrap(), "false true false");
    g.eval("world:find('door'):remove()").unwrap();
    run(&mut g, &a, 2);
    assert_eq!(g.eval(ways).unwrap(), "true false true");
    let store = g.world.borrow_mut().kept(true);
    let mut g = Game::new(&a, "s", store).unwrap();
    run(&mut g, &a, 2);
    assert_eq!(g.eval("return world:find('door') == nil").unwrap(), "true");
    assert_eq!(g.eval(ways).unwrap(), "true false true");
}
#[test]
fn an_edit_while_playing_leaves_alone_what_a_script_set() {
    let scene = "[env]\nfog = 0.01\n[[entity]]\nname = \"a\"\n";
    let (_, g) = begin("ways_game", scene, &[]);
    let mut w = g.world.borrow_mut();
    let old = w.scene.clone();
    w.scene.env.fog = 0.5;
    let mut new = old.clone();
    new.mist.push(Default::default());
    w.retune(&old, &new).unwrap();
    assert_eq!((w.scene.env.fog, w.scene.mist.len()), (0.5, 1));
    let old = new.clone();
    new.env.fog = 0.02;
    w.retune(&old, &new).unwrap();
    assert_eq!(w.scene.env.fog, 0.02);
}
#[test]
fn a_prefab_in_a_map_brings_its_rows() {
    let coins = "[[place]]\nsprite = \"doll\"\nrows = \"\"\"\n0 0\n2 0\n\"\"\"\n";
    let files = [
        ("scenes/s.toml", "[canvas]\n[[map]]\ntiles = \"doll\"\nrows = \"#o\"\nthings = { o = \"coins\" }\n"),
        ("tiles/doll.toml", "size = 4\n[tile.rock]\nkey = \"#\"\nsolid = true\n"),
        ("prefabs/coins.toml", coins),
        ("scripts/s.luau", ""),
    ];
    let a = game("ways_map", &files);
    puppet::doll(&a);
    std::fs::copy(a.game.join("sprites/doll.png"), a.game.join("tiles/doll.png")).unwrap();
    let g = Game::new(&a, "s", Default::default()).unwrap();
    let at: Vec<f32> = g.world.borrow().entities.iter().map(|e| e.pos.x).collect();
    assert!(at.len() == 2 && (at[1] - at[0] - 2.0).abs() < 1e-3, "{at:?}");
}
#[test]
fn a_scene_loads_the_pictures_of_its_cloth() {
    let flag = "[[cloth]]\nmodel = \"worm\"\npaint = { cloth = \"silk\" }\n";
    let silk = "[silk]\na = { set = \"silk\" }\n";
    let more = [("scenes/s.toml", flag), ("scripts/s.luau", ""), ("materials.toml", silk)];
    let a = game("ways_cloth", &more);
    assert!(a.needs_of("s").unwrap().sets.contains("silk"));
    let more = [("scenes/s.toml", "preload = [\"mast\"]\n"), ("scripts/s.luau", ""), ("materials.toml", silk)];
    let a = game("ways_cloth", &[&more[..], &[("prefabs/mast.toml", flag)]].concat());
    assert!(a.needs_of("s").unwrap().sets.contains("silk"));
}
#[test]
fn what_somebody_holds_goes_through_a_seam_and_back() {
    let scene = "[[entity]]\nname = \"hero\"\ncharacter = \"vine\"\n[[entity]]\nname = \"cart\"\nmodel = \"worm\"\n";
    let vine = "model = \"worm\"\nbody = \"spine\"\nidle = \"calm\"\nradius = 0.3\nheight = 1\n";
    let begins = "function start()
        if store.began then return end
        store.began = true
        local torch = world:spawn{ name = 'torch', effect = 'campfire', save = true, tags = { 'lit' } }
        torch:attach(world:find('hero'))
        world:spawn{ name = 'spark', light = { kind = 'spot', target = { 0, 0, 4 } } }:attach(torch)
    end";
    let files = [
        ("game.toml", "title = \"t\"\nstart = \"s\"\n[save]\nremember = \"all\"\n"),
        ("scenes/s.toml", scene),
        ("scenes/t.toml", scene),
        ("characters/vine.toml", vine),
        ("scripts/s.luau", begins),
        ("scripts/t.luau", ""),
    ];
    let a = game("ways_seam", &files);
    let mut g = Game::new(&a, "s", Default::default()).unwrap();
    run(&mut g, &a, 3);
    let whole = |g: &Game, scene: &str, x: f32| {
        let w = g.world.borrow();
        assert_eq!(w.scene_name, scene);
        let one = |n: &str| {
            let all: Vec<_> = w.entities.iter().filter(|e| e.name == n).collect();
            assert_eq!(all.len(), 1, "{n} in {scene}");
            all[0]
        };
        let (hero, torch, spark) = (one("hero"), one("torch"), one("spark"));
        assert!((hero.pos.x - x).abs() < 0.1, "{} instead of {x}", hero.pos.x);
        assert_eq!([torch, spark].map(|e| e.parent()), [Some(hero.id), Some(torch.id)]);
        assert_eq!(w.fx.sources.iter().map(|s| s.follow).collect::<Vec<_>>(), [Some(torch.id)]);
        assert!(torch.saved.is_some() && torch.tags == ["lit"]);
        spark.light.as_ref().unwrap().target.unwrap().x
    };
    assert_eq!(whole(&g, "s", 0.0), 0.0);
    g.eval("world:load('t', { shift = v3(-8, 0, 0), carry = { 'hero' } })").unwrap();
    run(&mut g, &a, 1);
    assert_eq!(whole(&g, "t", -8.0), -8.0);
    g.eval("world:find('hero').pos = v3(3, 0, 0)").unwrap();
    run(&mut g, &a, 2);
    g.eval("world:load('s', { shift = v3(8, 0, 0), carry = { 'hero' } })").unwrap();
    run(&mut g, &a, 1);
    assert_eq!(whole(&g, "s", 11.0), 0.0);
}
#[test]
fn a_seat_that_stays_behind_carries_nobody() {
    let scene = "[[entity]]\nname = \"cart\"\nmodel = \"worm\"\n[[entity]]\nname = \"hero\"\ncharacter = \"vine\"\n";
    let other = "[[entity]]\nname = \"rock\"\nmodel = \"worm\"\n";
    let vine = "model = \"worm\"\nbody = \"spine\"\nidle = \"calm\"\nradius = 0.3\nheight = 1\n";
    let next = format!("{other}{scene}");
    let files = [("scenes/s.toml", scene), ("scenes/t.toml", &next[..]), ("characters/vine.toml", vine)];
    let a = game("ways_seat", &files);
    let on = |carry: &[&str]| {
        let world = |n: &str| World::new(&a, n, SceneDesc::load(&a, n).unwrap(), 1).unwrap();
        let (mut old, mut new) = (world("s"), world("t"));
        let (hero, cart) = (old.find("hero").unwrap(), old.find("cart").unwrap());
        let (from, reins) = (Vec3::X, Default::default());
        let seat = Mount { on: cart, k: 1.0, rate: 0.0, side: 1.0, from, turn: 0.0, place: None, chair: None, reins };
        old.get_mut(hero).unwrap().char.as_mut().unwrap().mount = Some(seat);
        let carry = carry.iter().map(|n| n.to_string()).collect();
        new.take_over(&mut old, &Seam { shift: Vec3::ZERO, carry, data: Default::default() }).unwrap();
        let on = new.get(new.find("hero").unwrap()).unwrap().char.as_ref().unwrap().mount.map(|m| m.on);
        on.map(|id| new.get(id).unwrap().name.clone())
    };
    assert_eq!(on(&["hero"]), None);
    assert_eq!(on(&["hero", "cart"]).as_deref(), Some("cart"));
}
#[test]
fn a_field_of_a_simulation_takes_whole_numbers_and_ids() {
    let sim = "[ground]\narea = [-20, -20, 20, 20]\ncell = 4\n\
               [kind.hare]\nfields = { food = 0, friend = { to = \"hare\" } }\n";
    let (a, mut g) = begin("ways_meadow", "sim = \"meadow\"\n", &[("sims/meadow.toml", sim)]);
    run(&mut g, &a, 2);
    g.eval("one = sim:spawn('hare', { pos = v3(2, 0, 2), food = 3 })").unwrap();
    g.eval("two = sim:spawn('hare', { pos = v3(6, 0, 2), food = 0.5, friend = one })").unwrap();
    assert_eq!(g.eval("return sim:get(one, 'food'), sim:get(two, 'friend') == one").unwrap(), "3 true");
    g.eval("sim:set(one, 'food', 7) sim:set(one, 'friend', two)").unwrap();
    assert_eq!(g.eval("return sim:get(one, 'food'), sim:get(one, 'friend') == two").unwrap(), "7 true");
}
