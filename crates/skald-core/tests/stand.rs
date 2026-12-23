//! Speichern und Laden: Steht nach dem Laden alles so da wie beim Speichern?
mod hilfe;

use hilfe::{game, puppe, run};
use skald_core::{assets::Assets, input::Input, script::Game};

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
    assert_eq!((w.weather.name.as_str(), w.scene.fire.unwrap().power, w.scene.env.fog), ("storm", 0.0, 0.02));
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
