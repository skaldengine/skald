//! Speichern und Laden: Steht nach dem Laden alles so da wie beim Speichern?
mod hilfe;

use hilfe::{game, puppe, run};
use skald_core::{assets::Assets, input::Input, script::Game, world::AudioCmd};

/// Dasselbe Spiel aus seinem Spielstand
fn again(g: &Game, a: &Assets) -> Game {
    let store = g.world.borrow_mut().kept(true);
    Game::new(a, "s", store).unwrap()
}
#[test]
fn things_with_the_same_name_are_told_apart() {
    let one = |x: u32| format!("[[prefab]]\nprefab = \"coin\"\npos = [{x}, 0, 0]\n");
    let files = [
        ("scenes/s.toml", &format!("{}{}{}", one(0), one(2), one(4))[..]),
        ("prefabs/coin.toml", "[[entity]]\nname = \"coin\"\ntags = [\"coin\"]\nlight = {}\n"),
        ("scripts/s.luau", "function start() if world.restored then return end world:all('coin')[2]:remove() end"),
    ];
    let a = game("stand_gleich", &files);
    let mut g = Game::new(&a, "s", Default::default()).unwrap();
    run(&mut g, &a, 2);
    let at = |g: &Game| g.world.borrow().entities.iter().map(|e| e.pos.x).collect::<Vec<_>>();
    let left = at(&g);
    assert_eq!(left.len(), 2);
    let mut g = again(&g, &a);
    run(&mut g, &a, 2);
    assert_eq!(at(&g), left, "another one is gone");
}
#[test]
fn a_scene_that_does_not_begin_takes_nothing_with_it() {
    let files =
        [("scenes/s.toml", ""), ("scripts/s.luau", ""), ("scenes/t.toml", ""), ("scripts/t.luau", "error('broken')")];
    let a = game("stand_kaputt", &files);
    let mut g = Game::new(&a, "s", Default::default()).unwrap();
    g.eval("store.coins = 3; world:load('t')").unwrap();
    let input = || Input { dt: 1.0 / 60.0, ..Default::default() };
    assert!((0..3).any(|_| g.tick(&a, input(), [1920, 1080]).is_err()));
    assert_eq!(g.world.borrow().store["coins"].as_f64(), Some(3.0));
}
#[test]
fn a_new_game_finds_the_world_as_it_was_built() {
    let files = [
        ("game.toml", "title = \"t\"\nstart = \"s\"\n[save]\nremember = \"all\"\n"),
        ("scenes/s.toml", "[[entity]]\nname = \"vase\"\nlight = {}\n"),
        ("scripts/s.luau", ""),
        ("scenes/t.toml", ""),
        ("scripts/t.luau", ""),
    ];
    let a = game("stand_neu", &files);
    let mut g = Game::new(&a, "s", Default::default()).unwrap();
    let mut gone = |code: &str| {
        g.eval(code).unwrap();
        run(&mut g, &a, 3);
        g.eval("return world:find('vase') == nil").unwrap()
    };
    gone("world:find('vase'):remove(); world:load('t')");
    assert_eq!(gone("world:load('s')"), "true", "a scene that is remembered");
    assert_eq!(gone("require('skald/save').fresh('s')"), "false");
    assert_eq!(g.changes, 3, "the same scene from its start is a change too");
}
#[test]
fn the_sky_the_fire_and_the_weather_stay() {
    let scene = "[sky]\ntime = 8\nspeed = 60\n[weather]\nstate = \"clear\"\n[fire]\npower = 5\n";
    let a = game("stand_himmel", &[("scenes/s.toml", scene), ("scripts/s.luau", "")]);
    let mut g = Game::new(&a, "s", Default::default()).unwrap();
    g.eval("world.weather:set('storm', 0); world.fire_power = 0; world.env.fog = 0.02").unwrap();
    run(&mut g, &a, 120);
    let g = again(&g, &a);
    let w = g.world.borrow();
    let sky = w.scene.sky.as_ref().unwrap();
    assert!((9.9..10.2).contains(&sky.time) && sky.speed == 60.0, "{}", sky.time);
    assert_eq!((w.weather.name.as_str(), w.scene.fire.as_ref().unwrap().power, w.scene.env.fog), ("storm", 0.0, 0.02));
}
#[test]
fn a_flat_scene_keeps_its_bodies_and_its_camera() {
    let scene = "[canvas]\n[[entity]]\nname = \"door\"\nbody = { size = [1, 2] }\n\
                 [[entity]]\nname = \"box\"\npos = [4, 0, 0]\nbody = { kind = \"loose\", gravity = 0 }\n";
    let a = game("stand_flach", &[("scenes/s.toml", scene), ("scripts/s.luau", "")]);
    let mut g = Game::new(&a, "s", Default::default()).unwrap();
    let change = "world:find('door'):collider(false); world:find('box').pos = v3(6, 1, 0); canvas.at = v2(3, 2)";
    g.eval(&format!("{change}; canvas.zoom = 2")).unwrap();
    run(&mut g, &a, 5);
    let mut g = again(&g, &a);
    run(&mut g, &a, 5);
    assert_eq!(g.eval("return canvas.zoom, canvas.at.x, canvas.at.y").unwrap(), "2 3 2");
    assert_eq!(g.eval("return canvas:free(v2(0, 1), v2(0.5, 0.5)), world:find('box').pos.x").unwrap(), "true 6");
}
#[test]
fn doors_stay_open_and_locked() {
    let door = |n: &str, x: u32| {
        format!(
            "[[entity]]\nname = \"{n}\"\npos = [{x}, 1, 0]\ncollider = {{ shape = \"box\", size = [0.5, 1, 0.05] }}\n\
             [[nav.door]]\nname = \"{n}\"\nlocked = true\nhinge = [-0.5, 0, 0]\n"
        )
    };
    let floor = "[[entity]]\npos = [0, -0.5, 0]\ncollider = { shape = \"box\", size = [6, 0.5, 4] }\n";
    let scene = format!("[nav]\ncell = 0.25\n{floor}{}{}", door("a", 0), door("b", 3));
    let a = game("stand_tuer", &[("scenes/s.toml", &scene), ("scripts/s.luau", "")]);
    let mut g = Game::new(&a, "s", Default::default()).unwrap();
    assert_eq!(g.eval("return nav:open('b')").unwrap(), "false");
    g.eval("nav:lock('a', false); nav:open('a')").unwrap();
    run(&mut g, &a, 90);
    let state = "local a, b = nav:door('a'), nav:door('b'); return a.open, a.locked, b.open, b.locked";
    assert_eq!(g.eval(state).unwrap(), "1 false 0 true");
    let pose = |g: &Game| g.world.borrow().get(g.world.borrow().find("a").unwrap()).unwrap().xform();
    let open = pose(&g);
    let mut g = again(&g, &a);
    run(&mut g, &a, 300);
    assert_eq!(g.eval(state).unwrap(), "1 false 0 true");
    assert!(pose(&g).abs_diff_eq(open, 1e-3));
    // Und zu ist sie wieder genau in ihrem Rahmen
    g.eval("nav:close('a')").unwrap();
    run(&mut g, &a, 90);
    let e = pose(&g);
    assert!(e.w_axis.truncate().distance(glam::Vec3::Y) < 1e-3 && e.x_axis.x > 0.999, "{e:?}");
}
#[test]
fn a_figure_of_parts_keeps_what_a_script_did_to_it() {
    let scene = "[canvas]\n[[entity]]\nname = \"doll\"\nsprite = { image = \"doll\" }\n";
    let a = game("stand_puppe", &[("scenes/s.toml", scene), ("scripts/s.luau", "")]);
    puppe::doll(&a);
    let mut g = Game::new(&a, "s", Default::default()).unwrap();
    let change = "local d = world:find('doll'); d:turn('arm', 40); d:reach('aim', v3(1, 2, 0)); d:part('leg', false)";
    g.eval(&format!("{change}; d:part('arm', 'glove'); d:play('walk'); d:play('breathe')")).unwrap();
    run(&mut g, &a, 5);
    let want = "walk | arm=40 | aim=1,2 | arm=glove leg= | breathe";
    assert_eq!(puppe::state(&g, "doll"), want);
    let mut g = again(&g, &a);
    run(&mut g, &a, 5);
    assert_eq!(puppe::state(&g, "doll"), want);
}
#[test]
fn a_new_game_begins_with_untouched_scenes() {
    let info = "title = \"t\"\nstart = \"s\"\n[save]\nremember = \"all\"\n";
    let scene = "[[entity]]\nname = \"box\"\npos = [4, 0, 0]\n";
    let a = game("stand_frisch", &[("game.toml", info), ("scenes/s.toml", scene), ("scripts/s.luau", "")]);
    let mut g = Game::new(&a, "s", Default::default()).unwrap();
    let x = "return world:find('box').pos.x";
    g.eval("world:find('box').pos = v3(6, 0, 0); store.gold = 5; world:load('s')").unwrap();
    run(&mut g, &a, 2);
    assert_eq!(g.eval(x).unwrap(), "6");
    g.eval("require('skald/save').fresh('s', { 'gold' }); store.hard = true").unwrap();
    run(&mut g, &a, 2);
    assert_eq!(g.eval(x).unwrap(), "4");
    assert_eq!(g.eval("return store.gold == nil, store.hard").unwrap(), "true true");
}
#[test]
fn the_played_time_goes_on_in_the_next_scene() {
    let a = game("stand_zeit", &[("scenes/s.toml", ""), ("scripts/s.luau", "require('skald/save').every = 60")]);
    let store = serde_json::json!({"_played": 3600.0});
    let mut g = Game::new(&a, "s", store.as_object().unwrap().clone()).unwrap();
    run(&mut g, &a, 60);
    g.eval("world:load('s')").unwrap();
    run(&mut g, &a, 60);
    let state = "local save = require('skald/save'); return save.played > 3601.5, #save.list()";
    assert_eq!(g.eval(state).unwrap(), "true 0", "nothing was due yet");
}
#[test]
fn parts_go_on_where_they_were_when_their_scene_comes_back() {
    let info = "title = \"t\"\nstart = \"s\"\n[save]\nremember = \"all\"\n";
    let scene = "[[entity]]\nmodel = \"wurm\"\npos = [4, 1, 0]\nparts.door = { move = [0, 3, 0], secs = 0.1 }\n\
                 [[entity]]\nname = \"coin\"\npos = [40, 1, 0]\nparts.spin = { float = 0.5, every = 2 }\n";
    let script = "parts = require('skald/parts')\nfunction door() return parts.all('door')[1] end";
    let a = game("stand_teile", &[("game.toml", info), ("scenes/s.toml", scene), ("scripts/s.luau", script)]);
    let mut g = Game::new(&a, "s", Default::default()).unwrap();
    let state = "return door().on, math.round(door().e.pos.y * 100), door().home.y, parts.all('spin')[1].home.y";
    g.eval("door().on = true; parts.signal('alarm', true)").unwrap();
    run(&mut g, &a, 30);
    let was = g.eval(state).unwrap();
    assert_eq!(was, "true 400 1 1");
    g.eval("world:load('s')").unwrap();
    run(&mut g, &a, 30);
    assert_eq!(g.eval(state).unwrap(), was, "after coming back");
    let mut g = again(&g, &a);
    run(&mut g, &a, 30);
    assert_eq!(g.eval(state).unwrap(), was, "after loading");
    assert_eq!(g.eval("return parts.on('alarm')").unwrap(), "true");
}
#[test]
fn a_lamp_and_other_looks_stay() {
    let scene = "[[entity]]\nname = \"lamp\"\nlight = { power = 5 }\nfire = {}\n[[entity]]\nname = \"rock\"\n";
    let a = game("stand_aussehen", &[("scenes/s.toml", scene), ("scripts/s.luau", "")]);
    let mut g = Game::new(&a, "s", Default::default()).unwrap();
    let change = "local l, r = world:find('lamp'), world:find('rock'); l:light{ kind = 'spot', outer = 20, range = 9 }; \
                  l.power = 8; l.fire_tint = v3(0.5, 1, 0.25); l.fire_lean = v3(1, 7, 0.5); r.channels = { 2 }; r.climb = false; r.snow = 0.5; \
                  r:light{ range = 4 }; r.name = 'stone'";
    g.eval(change).unwrap();
    assert_eq!(g.eval("local l = world:find('lamp').fire_lean; return l.x, l.y, l.z").unwrap(), "1 0 0.5");
    run(&mut g, &a, 2);
    let state = "local l, r = world:find('lamp'), world:find('stone'); local d = l:light(); return d.kind, d.outer, \
                 d.range, l.power, l.fire_tint.x, r.channels[1], r.climb, r.snow, r:light().range";
    let was = g.eval(state).unwrap();
    assert_eq!(was, "spot 20 9 8 0.5 2 false 0.5 4");
    let mut g = again(&g, &a);
    assert_eq!(g.eval(state).unwrap(), was);
}
#[test]
fn an_effect_that_was_stopped_does_not_begin_again() {
    let one = |n: &str| format!("[[entity]]\nname = \"{n}\"\neffect = \"campfire\"\n");
    let scene = format!("{}{}{}", one("out"), one("low"), one("same"));
    let a = game("stand_effekt", &[("scenes/s.toml", &scene[..]), ("scripts/s.luau", "")]);
    let mut g = Game::new(&a, "s", Default::default()).unwrap();
    g.eval("fx:stop(world:find('out')); fx:rate(world:find('low'), 0.25)").unwrap();
    run(&mut g, &a, 2);
    let state = |g: &Game| {
        let w = g.world.borrow();
        let rate = |n: &str| w.fx.sources.iter().find(|s| s.follow == w.find(n)).map(|s| s.rate);
        [rate("out"), rate("low"), rate("same")]
    };
    assert_eq!(state(&g), [None, Some(0.25), Some(1.0)]);
    let mut g = again(&g, &a);
    run(&mut g, &a, 2);
    assert_eq!(state(&g), [None, Some(0.25), Some(1.0)]);
}
#[test]
fn mood_gravity_water_and_volumes_stay() {
    let scene = "[[water]]\nname = \"lake\"\npos = [0, 1, 0]\nsize = [20, 20]\n\
                 [[entity]]\nname = \"punt\"\npos = [0, 1, 0]\nboat = {}\n[[volume]]\nname = \"fan\"\n\
                 size = [1, 1, 1]\nwind = [0, 5, 0]\n[[volume]]\nname = \"trap\"\nsize = [1, 1, 1]\n";
    let files = [("scenes/s.toml", scene), ("scripts/s.luau", ""), ("moods/red.toml", "fog = 0.3\n")];
    let a = game("stand_welt", &files);
    let mut g = Game::new(&a, "s", Default::default()).unwrap();
    let change = "world:find('punt'):moor(v3(1, 1, 0), 2); world:mood('red', 0); \
                  world:gravity(v3(0, -2, 0)); world:pool('lake'):tide(3, 0); \
                  world:volume('fan').wind = v3(1, 0, 0); world:volume('trap'):remove()";
    g.eval(change).unwrap();
    run(&mut g, &a, 2);
    let state = "return world.mood_name, world:gravity().y, world:pool('lake').level, world:volume('fan').wind.x, \
                 world:volume('trap') == nil";
    let was = g.eval(state).unwrap();
    assert_eq!(was, "red -2 3 1 true");
    assert!(g.eval("world:pool('lake'):tide(0 / 0, 1)").is_err(), "a height that is no number");
    let mut g = again(&g, &a);
    run(&mut g, &a, 2);
    assert_eq!(g.eval(state).unwrap(), was);
    let w = g.world.borrow();
    assert_eq!(w.phys.moored(w.find("punt").unwrap()).map(|m| m.1), Some(2.0));
}
#[test]
fn the_music_goes_on_after_loading_and_in_the_next_scene() {
    let script = "function start() if store.fight then play_music('drums', 0.9) end end";
    let a = game("stand_musik", &[("scenes/s.toml", ""), ("scripts/s.luau", script)]);
    let heard = |g: &Game| -> Vec<(String, f32)> {
        let all = std::mem::take(&mut g.world.borrow_mut().audio);
        let loops = all.into_iter().filter_map(|c| match c {
            AudioCmd::Loop { key, vol, .. } => Some((key, vol)),
            _ => None,
        });
        loops.collect()
    };
    let (calm, drums) = ("music:calm".to_string(), "music:drums".to_string());
    let mut g = Game::new(&a, "s", Default::default()).unwrap();
    g.eval("play_music('calm', 0.5)").unwrap();
    assert_eq!(heard(&g), [(calm.clone(), 0.5)]);
    let mut b = again(&g, &a);
    assert_eq!(heard(&b), [(calm.clone(), 0.5)], "after loading");
    b.eval("play_music('calm', 0.5); play_music('calm')").unwrap();
    assert_eq!(heard(&b), [(calm.clone(), 0.5)], "named once more by this scene");
    g.eval("store.fight = true; world:load('s')").unwrap();
    run(&mut g, &a, 2);
    assert_eq!(heard(&g), [(calm, 0.0), (drums, 0.9)], "the next scene chooses another");
}
#[test]
fn a_flat_scene_keeps_its_night_and_its_cut_links() {
    let scene = "[canvas]\n[[layer]]\nname = \"far\"\nparallax = 0.5\n[[air]]\namount = 0.1\n[[entity]]\nname = \"doll\"\n\
                 sprite = { image = \"doll\" }\n[[entity]]\nname = \"lamp\"\npos = [0, 4, 0]\nbody = { kind = \"loose\" }\n\
                 [[link]]\na = \"lamp\"\nat = [0, 5]\nkind = \"rope\"\n[[link]]\na = \"lamp\"\nat = [1, 5]\nkind = \"rope\"\n";
    let a = game("stand_nacht", &[("scenes/s.toml", scene), ("scripts/s.luau", "")]);
    puppe::doll(&a);
    let mut g = Game::new(&a, "s", Default::default()).unwrap();
    let change = "canvas:set{ ambient = { 0.1, 0.1, 0.2 } }; canvas:layer('far', { visible = false }); \
                  canvas:air(1, { amount = 0.75 }); canvas:cut(world:find('lamp')); world:find('lamp').gravity = 0; \
                  world:find('doll').order = 3";
    g.eval(change).unwrap();
    run(&mut g, &a, 2);
    let check = |g: &Game| {
        let w = g.world.borrow();
        let p = w.flat.as_ref().unwrap();
        let d = &p.desc;
        let far = d.layers.iter().find(|l| l.name == "far").unwrap();
        assert_eq!((d.canvas.ambient, far.visible, d.airs[0].amount), ([0.1, 0.1, 0.2], false, 0.75));
        assert_eq!(p.space.joined(), 0);
    };
    check(&g);
    let mut g = again(&g, &a);
    check(&g);
    assert_eq!(g.eval("return world:find('doll').order, world:find('lamp').gravity").unwrap(), "3 0");
}
