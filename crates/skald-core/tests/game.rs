mod support;

use skald_core::{input::Replay, script::Game, world::AudioCmd};
use support::{frame, game, place, run};

const BOX: &str = "[[entity]]\nname = \"gate\"\npos = [0, 1, 0]\ncollider = { shape = \"box\", size = [1, 1, 1] }\n";

#[test]
fn colliders_follow_and_switch() {
    let a = game(
        "collider",
        &[
            ("scenes/s.toml", BOX),
            (
                "scripts/s.luau",
                "function treffer(x) local h = world:ray(v3(x, 1, 9), v3(0, 0, -1), 20); return h and h.dist end",
            ),
        ],
    );
    let mut g = Game::new(&a, "s", Default::default()).unwrap();
    let mut at = |code: &str, x: f32| {
        g.eval(code).unwrap();
        run(&mut g, &a, 1);
        g.eval(&format!("return treffer({x})")).unwrap()
    };
    assert_eq!(at("", 0.0), "8");
    assert_eq!((at("world:find('gate').pos = v3(5, 1, 0)", 5.0), at("", 0.0)), ("8".into(), "nil".into()));
    assert_eq!(at("world:find('gate').scale = 2", 5.0), "7");
    assert_eq!(at("world:find('gate'):collider(false)", 5.0), "nil");
    assert_eq!(at("local t = world:find('gate'); t.pos = v3(-5, 1, 0); t.scale = 1; t:collider(true)", -5.0), "8");
    assert!(g.eval("world:spawn{ light = {} }:collider(true)").unwrap_err().to_string().contains("has no collider"));
}

#[test]
fn a_save_says_which_version_wrote_it() {
    let info = |v: &str| format!("title = 't'\nstart = 's'\n{v}");
    let open = |v: &str| {
        let files = [("scenes/s.toml", ""), ("scripts/s.luau", ""), ("game.toml", &info(v))];
        let a = game("fassung", &files);
        let mut g = Game::new(&a, "s", Default::default()).unwrap();
        g.eval(
            "_saves.write('one') local s = _saves.list()[1] return world.version .. '|' .. s.game_version .. s.version",
        )
        .unwrap()
    };
    assert_eq!(open("version = '1.4.2'"), "1.4.2|1.4.21");
    assert_eq!(open(""), "|1");
}

#[test]
fn loose_bodies_ride_and_fall() {
    let ball =
        "[[entity]]\nname = \"ball\"\npos = [0, 2.3, 0]\nmass = 1\ncollider = { shape = \"sphere\", size = [0.3] }\n";
    let a = game("lose", &[("scenes/s.toml", &format!("{BOX}{ball}")), ("scripts/s.luau", "")]);
    let mut g = Game::new(&a, "s", Default::default()).unwrap();
    let y = |g: &Game| g.world.borrow().get(g.world.borrow().find("ball").unwrap()).unwrap().pos.y;
    run(&mut g, &a, 300);
    assert!((y(&g) - 2.3).abs() < 0.05, "{}", y(&g));
    for _ in 0..60 {
        g.eval("local t = world:find('gate'); t.pos += UP * 0.02").unwrap();
        run(&mut g, &a, 1);
    }
    assert!((y(&g) - 3.5).abs() < 0.1, "{}", y(&g));
    run(&mut g, &a, 300);
    g.eval("world:find('gate').pos = v3(50, 0, 0)").unwrap();
    run(&mut g, &a, 30);
    assert!(y(&g) < 3.0, "{}", y(&g));
}

#[test]
fn fire_alone_is_an_entity() {
    let a = game(
        "fire",
        &[
            ("scenes/s.toml", "[[entity]]\nname = \"f\"\nfire = { power = 5 }"),
            ("scenes/empty.toml", "[[entity]]\npos = [1, 0, 0]"),
            ("scripts/s.luau", ""),
        ],
    );
    let g = Game::new(&a, "s", Default::default()).unwrap();
    assert_eq!(g.world.borrow().view(&Default::default(), &Default::default()).fires.len(), 1);
    assert!(Game::new(&a, "empty", Default::default()).err().unwrap().to_string().contains("fire"));
}

#[test]
fn replay_file_repeats_the_run() {
    let s = "go(function() while true do wait(0.1); store.n = (store.n or 0) + rand() * (factor or 1) end end)\nif store.los and world.scene == 's' then go(function() wait(0.5); world:load('b') end) end";
    let a =
        game("replay", &[("scenes/s.toml", ""), ("scenes/b.toml", ""), ("scripts/s.luau", s), ("scripts/b.luau", s)]);
    let mut store = serde_json::Map::new();
    store.insert("los".into(), true.into());
    let mut g = Game::new(&a, "s", store).unwrap();
    run(&mut g, &a, 20);
    g.eval("factor = 100").unwrap();
    run(&mut g, &a, 40);
    g.eval("factor = 3").unwrap();
    run(&mut g, &a, 20);
    g.eval("store.finish = true").unwrap();
    let state = |g: &Game| (g.world.borrow().scene_name.clone(), g.world.borrow().store.clone());
    let want = state(&g);
    assert!(want.0 == "b" && want.1.contains_key("finish"));
    let p = a.root.join("x.replay");
    g.replay.save(&p).unwrap();
    let mut r = Replay::load(&p, &a.desk.settings.actions).unwrap();
    let again = Game::play(&a, &r, usize::MAX).unwrap();
    assert_eq!(state(&again), want);
    assert_eq!(again.replay.evals, r.evals);
    assert_eq!(state(&again.resimulate(&a, 80, std::time::Duration::MAX).unwrap()), want);
    let early = again.resimulate(&a, 10, std::time::Duration::MAX).unwrap();
    assert_eq!((early.replay.evals.len(), early.world.borrow().scene_name.as_str()), (0, "s"));
    r.seed = 8;
    assert_ne!(state(&Game::play(&a, &r, usize::MAX).unwrap()), want);
}

#[test]
fn a_file_wins_over_what_was_only_tried() {
    let a = game("tried", &[("scenes/s.toml", "[env]\nfog = 0.1\n"), ("scripts/s.luau", "")]);
    let mut g = Game::new(&a, "s", Default::default()).unwrap();
    run(&mut g, &a, 5);
    g.eval(&Replay::tried("world:env_pin('fog', 0.7)")).unwrap();
    g.eval("store.gate = 'open'").unwrap();
    run(&mut g, &a, 5);
    let again = |g: &Game| {
        let g = g.resimulate(&a, 10, std::time::Duration::MAX).unwrap();
        let w = g.world.borrow();
        (w.env().fog, w.store["gate"].clone())
    };
    assert_eq!(again(&g), (0.7, "open".into()), "going back in time keeps it");
    std::fs::write(place("tried").join("games/t/scenes/s.toml"), "[env]\nfog = 0.3\n").unwrap();
    assert!(g.replay.has_tried(|code| code.starts_with("world:env_pin(")));
    g.replay.drop_tried();
    assert!(!g.replay.has_tried(|_| true));
    assert_eq!((again(&g), g.replay.evals.len()), ((0.3, "open".into()), 2));
}

const WORM: &str = "model = \"worm\"\nbody = \"spine\"\nidle = \"calm\"\nradius = 0.3\nheight = 1\n";

#[test]
fn reload_keeps_characters_apart() {
    let (x, y) = (format!("{WORM}weight = 10"), format!("{WORM}weight = 20"));
    let a = game(
        "figures",
        &[
            (
                "scenes/s.toml",
                "[[entity]]\nname = \"a\"\ncharacter = \"x\"\n[[entity]]\nname = \"b\"\ncharacter = \"y\"",
            ),
            ("scripts/s.luau", ""),
            ("characters/x.toml", &x),
            ("characters/y.toml", &y),
        ],
    );
    let mut g = Game::new(&a, "s", Default::default()).unwrap();
    g.world.borrow_mut().reload_anims(&a).unwrap();
    let weight =
        |n: &str| g.world.borrow().get(g.world.borrow().find(n).unwrap()).unwrap().char.as_ref().unwrap().desc.weight;
    assert_eq!((weight("a"), weight("b")), (10.0, 20.0));
    let speed = "local a = world:find('a'); local v = a.clip_speed; a:play('calm', { speed = 0.5 }); local p = a.clip_speed; a.clip_speed = 2; return v, p, a.clip_speed";
    assert_eq!(g.eval(speed).unwrap(), "1 0.5 2");
}

#[test]
fn combat_reports_real_damage() {
    let s = "local combat = require('skald/combat')\nlocal a, b = combat.fighter(world:find('a'), { hp = 100 }), combat.fighter(world:find('b'), { hp = 100 })\na.power = 2.5\non('damage', function(ev) menge = ev.amount end)\nfunction los() combat.damage(b, a, { damage = 10, sound = 'clank' }, v3(), v3()); return menge, b.hp end";
    let a = game(
        "fight",
        &[
            (
                "scenes/s.toml",
                "[[entity]]\nname = \"a\"\ncharacter = \"x\"\n[[entity]]\nname = \"b\"\ncharacter = \"x\"",
            ),
            ("scripts/s.luau", s),
            ("characters/x.toml", WORM),
        ],
    );
    let mut g = Game::new(&a, "s", Default::default()).unwrap();
    assert_eq!(g.eval("return los()").unwrap(), "25 75");
    assert!(matches!(&g.world.borrow().audio[..], [AudioCmd::Play { name, .. }] if name == "clank"));
}

#[test]
fn a_seam_brings_the_hero_along() {
    let hero = "[[entity]]\nname = \"held\"\ncharacter = \"worm\"\npos = [0, 0, 0]\n";
    let a = game(
        "seam",
        &[
            ("characters/worm.toml", WORM),
            ("scenes/s.toml", hero),
            ("scenes/t.toml", hero),
            ("scripts/s.luau", "function start() world:prepare('t') end"),
            ("scripts/t.luau", "function start() kam = world.arrival end"),
        ],
    );
    let mut g = Game::new(&a, "s", Default::default()).unwrap();
    run(&mut g, &a, 3);
    assert_eq!(g.preparing(), Some("t"));
    let code = "local h = world:find('held'); h.pos = v3(4, 1, -2); cam.pos = v3(1, 2, 3); store.gold = 5
        world:find('held').yaw = 30; world:load('t', { shift = v3(-8, 5, 0.25), carry = { 'held' }, data = { x = 7 } })";
    g.eval(code).unwrap();
    run(&mut g, &a, 1);
    let w = g.world.borrow();
    assert_eq!((&w.scene_name[..], w.cut), ("t", false));
    let e = w.get(w.find("held").unwrap()).unwrap();
    let c = e.char.as_ref().unwrap();
    assert!((e.pos.x + 4.0).abs() < 1e-4 && (e.pos.z + 1.75).abs() < 1e-4 && c.yaw == 30.0, "{}", e.pos);
    assert!((c.anim.global[0].1 - e.pos).length() < 1.5, "the bones stay behind: {}", c.anim.global[0].1);
    assert_eq!(w.cam.pos.to_array(), [-7.0, 7.0, 3.25]);
    assert!(w.lead > 0.0 && w.moved.is_some());
    drop(w);
    assert_eq!(g.eval("return kam.x, store.gold").unwrap(), "7 5");
    g.eval("world:load('s', { shift = v3(), carry = { 'nobody' } })").unwrap();
    let e = g.tick(&a, frame(), [1920, 1080]).unwrap_err();
    assert!(format!("{e:#}").contains("nothing called 'nobody'"), "{e:#}");
    assert!(g.eval("world:load('s', { shift = v3(0.1, 0, 0) })").unwrap_err().to_string().contains("multiple of 0.25"));
}

#[test]
fn an_edited_script_or_table_counts_at_once() {
    let main = "local m = require('part'); function start() value = m.x + data('number').y end";
    let files = [("scenes/s.toml", ""), ("scripts/s.luau", main), ("scripts/part.luau", "return { x = 1 }")];
    let a = game("stock", &[&files[..], &[("number.toml", "y = 10")]].concat());
    let value = |g: &Game| g.script.eval("return value").unwrap();
    assert_eq!(value(&Game::new(&a, "s", Default::default()).unwrap()), "11");
    std::fs::write(a.game.join("scripts/part.luau"), "return { x = 2 }").unwrap();
    std::fs::write(a.game.join("number.toml"), "y = 20").unwrap();
    assert_eq!(value(&Game::new(&a, "s", Default::default()).unwrap()), "22");
    std::fs::write(a.game.join("scripts/part.luau"), "return {\n x = }").unwrap();
    let e = Game::new(&a, "s", Default::default()).err().unwrap();
    assert!(format!("{e:#}").contains("scripts/part.luau:2"), "{e:#}");
}
