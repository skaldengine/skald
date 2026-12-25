//! Kleine 2D-Spiele aus Textdateien, ohne Bilder und ohne Grafikkarte.
mod hilfe;

use hilfe::{game, puppe, run};
use skald_core::{
    scene::SceneDesc,
    script::Game,
    tally,
    world::{Follow, World},
};

const SCENE: &str = r#"
[canvas]
[canvas.follow]
who = "hero"
dead = [1, 1]
ahead = 0
lag = [0, 0]
on_landing = true
[[pool]]
area = [6, -1, 14, 1]
[[entity]]
name = "floor"
pos = [0, -1, 0]
body = { size = [12, 1] }
[[entity]]
name = "hero"
body = { kind = "mover", size = [0.6, 1] }
[[entity]]
name = "box"
pos = [3, 2, 0]
body = { kind = "loose" }
[[entity]]
name = "duck"
pos = [10, 3, 0]
body = { kind = "loose" }
[[link]]
kind = "rope"
a = "box"
at = [3, 0.8]
"#;

/// Lage aller Dinge, auf das letzte Bit
fn all(g: &Game) -> String {
    let w = g.world.borrow();
    let p = w.flat.as_ref().unwrap();
    let things: Vec<_> = w.entities.iter().map(|e| (e.id, e.pos, e.rot)).collect();
    format!("{things:?} {:?} {:?}", p.eye, p.pools)
}
#[test]
fn a_table_for_a_trail_can_be_used_again_after_a_mistake() {
    let a = game("ebene_trail", &[("scenes/s.toml", SCENE), ("scripts/s.luau", "")]);
    let mut g = Game::new(&a, "s", Default::default()).unwrap();
    let said = g.eval(
        "local t = { who = world:find('hero'), life = 'long' }
        local ok = pcall(function() fx:trail(t) end)
        local kept = t.who == world:find('hero')
        t.life = 0.2
        return ok, kept, fx:trail(t) ~= nil",
    );
    assert_eq!(said.unwrap(), "false true true");
}
#[test]
fn a_script_cannot_give_a_layer_what_the_scene_file_refuses() {
    let layers = "[canvas]\n[[layer]]\nname = \"sky\"\n[[layer]]\nname = \"lake\"\n";
    let a = game("ebene_layer", &[("scenes/s.toml", layers), ("scripts/s.luau", "")]);
    let mut g = Game::new(&a, "s", Default::default()).unwrap();
    g.eval("canvas:layer('lake', { mirror = 'sky', haze = 0.5 })").unwrap();
    for (what, why) in [
        ("canvas:layer('lake', { name = 'sky' })", "keeps its name"),
        ("canvas:layer('lake', { mirror = 'sea' })", "no such layer"),
        ("canvas:layer('sky', { mirror = 'lake' })", "a mirror itself"),
    ] {
        let said = format!("{:#}", g.eval(what).unwrap_err());
        assert!(said.contains(why), "{what}: {said}");
    }
    let w = g.world.borrow();
    let all = &w.flat.as_ref().unwrap().desc.layers;
    let of = |n: &str| all.iter().find(|l| l.name == n).unwrap().mirror.clone();
    assert_eq!((all.len(), of("sky"), of("lake")), (3, String::new(), "sky".into()));
}
#[test]
fn a_flat_scene_goes_back_and_does_the_same_again() {
    let a = game("ebene_back", &[("scenes/s.toml", SCENE), ("scripts/s.luau", "")]);
    let mut g = Game::new(&a, "s", Default::default()).unwrap();
    run(&mut g, &a, 20);
    g.world.borrow_mut().begin_round();
    let (kept, before) = (g.world.borrow().keep(), all(&g));
    let once = |g: &mut Game| {
        g.eval("canvas:set{ gravity = 9 }; canvas.zoom = 2; world:find('hero').vel = v3(1, 6, 0)").unwrap();
        run(g, &a, 90);
        g.eval("world:find('box'):remove()").unwrap();
        run(g, &a, 5);
        all(g)
    };
    let first = once(&mut g);
    assert!(first != before);
    for _ in 0..2 {
        g.world.borrow_mut().go_back(&kept);
        assert_eq!(all(&g), before);
        assert_eq!(g.eval("return canvas.gravity, canvas.zoom").unwrap(), "30 1");
        assert!(g.eval("canvas.zoom = 0 / 0").is_err(), "a zoom that is no number");
        assert!(once(&mut g) == first, "it goes on differently");
    }
}
#[test]
fn the_camera_waits_for_the_landing() {
    let a = game("ebene_eye", &[("scenes/s.toml", SCENE), ("scripts/s.luau", "")]);
    let mut g = Game::new(&a, "s", Default::default()).unwrap();
    run(&mut g, &a, 10);
    let y = |g: &mut Game, what: &str| g.eval(&format!("return {what}")).unwrap().parse::<f32>().unwrap();
    let calm = y(&mut g, "canvas.at.y");
    g.eval("world:find('hero').vel = v3(0, 8, 0)").unwrap();
    run(&mut g, &a, 14);
    assert!(y(&mut g, "world:find('hero').pos.y") > 0.8);
    assert!((y(&mut g, "canvas.at.y") - calm).abs() < 0.01, "the camera jumps along");
}
#[test]
fn gravity_reaches_what_is_loose() {
    let a = game("ebene_pull", &[("scenes/s.toml", SCENE), ("scripts/s.luau", "")]);
    let mut g = Game::new(&a, "s", Default::default()).unwrap();
    run(&mut g, &a, 240);
    let high = |g: &mut Game, n: &str| g.eval(&format!("return world:find('{n}').pos.y")).unwrap().parse::<f32>();
    assert!(high(&mut g, "box").unwrap() < 0.1);
    g.eval("canvas:set{ gravity = -10 }").unwrap();
    run(&mut g, &a, 40);
    assert!(high(&mut g, "box").unwrap() > 0.5);
    g.eval("canvas:set{ gravity = 30 }; world:find('box').gravity = -1").unwrap();
    run(&mut g, &a, 40);
    assert!(high(&mut g, "box").unwrap() > 1.5);
}
#[test]
fn a_seamless_change_keeps_speed_and_view() {
    let files = [("scenes/s.toml", SCENE), ("scenes/t.toml", SCENE), ("scripts/s.luau", ""), ("scripts/t.luau", "")];
    let a = game("ebene_naht", &files);
    let mut g = Game::new(&a, "s", Default::default()).unwrap();
    run(&mut g, &a, 10);
    g.eval("canvas.zoom = 2; world:find('hero').vel = v3(3, 9, 0)").unwrap();
    run(&mut g, &a, 5);
    let now = |g: &Game| {
        let w = g.world.borrow();
        let id = w.find("hero").unwrap();
        (w.get(id).unwrap().pos.truncate(), w.vel2(id).unwrap(), w.flat.as_ref().unwrap().eye.clone())
    };
    let old = now(&g);
    g.eval("world:load('t', { shift = v3(-2, 0, 0), carry = { 'hero' } })").unwrap();
    run(&mut g, &a, 1);
    let new = now(&g);
    assert_eq!(g.world.borrow().scene_name, "t");
    assert!((new.0.x - old.0.x + 2.0).abs() < 0.11 && (new.1 - old.1).length() < 1.1, "{new:?} after {old:?}");
    assert!((new.2.at.x - old.2.at.x + 2.0).abs() < 0.11 && new.2.zoom == 2.0, "{new:?} after {old:?}");
}
#[test]
fn a_figure_of_parts_goes_back_with_its_bones() {
    let scene = "[canvas]\n[[entity]]\nname = \"doll\"\nsprite = { image = \"doll\" }\n";
    let a = game("ebene_puppe", &[("scenes/s.toml", scene), ("scripts/s.luau", "")]);
    puppe::doll(&a);
    let mut g = Game::new(&a, "s", Default::default()).unwrap();
    g.world.borrow_mut().begin_round();
    g.eval("world:find('doll'):turn('arm', 25)").unwrap();
    run(&mut g, &a, 10);
    let whole = |g: &Game| {
        let w = g.world.borrow();
        let s = w.get(w.find("doll").unwrap()).unwrap().sprite.as_ref().unwrap();
        format!("{:?} {:?}", s.rig, s.play)
    };
    let (kept, before) = (g.world.borrow().keep(), whole(&g));
    let once = |g: &mut Game| {
        g.eval("local d = world:find('doll'); d:turn('arm', 0); d:part('leg', false); d:play('walk')").unwrap();
        run(g, &a, 20);
        whole(g)
    };
    let first = once(&mut g);
    assert!(first != before);
    g.world.borrow_mut().go_back(&kept);
    assert_eq!(whole(&g), before);
    assert_eq!(once(&mut g), first, "it goes on differently");
}
#[test]
fn a_figure_shows_the_text_of_the_editor_where_it_is() {
    const FILE: &str = "sprites/doll.toml";
    let scene = "[canvas]\n[[entity]]\nname = \"doll\"\nsprite = { image = \"doll\" }\n";
    let a = game("ebene_text", &[("scenes/s.toml", scene), ("scripts/s.luau", "")]);
    puppe::doll(&a);
    let mut g = Game::new(&a, "s", Default::default()).unwrap();
    g.eval("world:find('doll'):turn('arm', 25)").unwrap();
    let mut w = g.world.borrow_mut();
    let id = w.find("doll").unwrap();
    assert!(w.wears2(FILE) && !w.wears2("sprites/dolly.toml"));
    w.pose2(FILE, "walk", 0.4);
    let turned = |w: &World| ["leg", "arm"].map(|b| w.bone2(id, b).unwrap().1.round());
    assert_eq!(turned(&w), [20.0, 25.0]);
    // Der Text ist anders, auf der Platte steht noch der alte
    let text = std::fs::read_to_string(a.game.join(FILE)).unwrap();
    let mut change = |new: &str| {
        a.unsaved.replace([(FILE.to_string(), new.into())].into());
        w.redraw2(&[FILE.to_string()].into()).map(|_| turned(&w)).map_err(|_| turned(&w))
    };
    assert_eq!(change(&text.replace("[0.4, 20]", "[0.4, 35]")), Ok([35.0, 25.0]));
    assert_eq!(change("[bone.body]\nat = 3"), Err([35.0, 25.0]));
    assert_eq!(change(&text), Ok([20.0, 25.0]));
    w.pose2(FILE, "", 0.0);
    assert_eq!(turned(&w), [0.0, 25.0]);
}
#[test]
fn a_map_shows_the_tiles_of_the_editor() {
    const FILE: &str = "tiles/doll.toml";
    let scene = "[canvas]\n[[map]]\nname = \"ground\"\ntiles = \"doll\"\nrows = \"#\"\n";
    let text = "size = 4\n[tile.rock]\nkey = \"#\"\nsolid = true\n";
    let a = game("ebene_kacheln", &[("scenes/s.toml", scene), ("scripts/s.luau", ""), (FILE, text)]);
    puppe::doll(&a);
    std::fs::copy(a.game.join("sprites/doll.png"), a.game.join("tiles/doll.png")).unwrap();
    let mut g = Game::new(&a, "s", Default::default()).unwrap();
    let mut f = Follow::adopt(&g.world.borrow());
    let mut change = |new: &str| {
        a.unsaved.replace([(FILE.to_string(), new.into())].into());
        let good = {
            let mut w = g.world.borrow_mut();
            let good = w.retile(&mut f, &[FILE.to_string()].into()).is_ok();
            w.adapt(&a, &mut f, SceneDesc::load(&a, "s").unwrap()).unwrap();
            good
        };
        let name = g.eval("return canvas:map('ground'):get(v2(0.1, 0.1))").unwrap();
        (good, name.trim_matches('"').to_string())
    };
    assert_eq!(change(text), (true, "rock".into()));
    assert_eq!(change(&text.replace("tile.rock", "tile.moss")), (true, "moss".into()));
    // Falscher Text: Die Karte bleibt, wie sie war
    assert_eq!(change("size = \"big\""), (false, "moss".into()));
    assert_eq!(change(text), (true, "rock".into()));
}
#[test]
fn a_changed_tile_makes_only_its_own_map_solid_again() {
    let map = |name: &str, x: i32| {
        format!("[[map]]\nname = \"{name}\"\ntiles = \"doll\"\npos = [{x}, 0]\nrows = \"\"\"\n##\n##\n\"\"\"\n")
    };
    let scene = format!("[canvas]\n{}{}{}", map("left", 0), map("mid", 20), map("right", 40));
    let text = "size = 4\n[tile.rock]\nkey = \"#\"\nsolid = true\n";
    let a = game("ebene_umriss", &[("scenes/s.toml", &scene), ("scripts/s.luau", ""), ("tiles/doll.toml", text)]);
    puppe::doll(&a);
    std::fs::copy(a.game.join("sprites/doll.png"), a.game.join("tiles/doll.png")).unwrap();
    let mut g = Game::new(&a, "s", Default::default()).unwrap();
    run(&mut g, &a, 2);
    let solid = |g: &Game| {
        let w = g.world.borrow();
        let s = &w.flat.as_ref().unwrap().stage;
        format!("{:?} {:?} {:?}", s.solids.still(), s.edges, s.mass)
    };
    let first = solid(&g);
    let mut turn = |tile: &str| {
        g.eval(&format!("canvas:map('mid'):set(canvas:map('mid').low + v3(0.1, 0.1, 0), {tile})")).unwrap();
        let made = tally::count("tile map made solid", || run(&mut g, &a, 2));
        (made, solid(&g))
    };
    let (made, open) = turn("nil");
    assert_eq!(made, 1);
    assert_ne!(open, first);
    assert_eq!(turn("'rock'"), (1, first));
}
/// Ein Gespräch zwischen zwei Bildern: Sie wenden sich einander zu, die Kamera bleibt beim Spiel
#[test]
fn people_talk_in_a_flat_scene() {
    let scene = "[canvas]\ngravity = 0
        [[entity]]\nname = \"hero\"\nsprite = \"person\"\npos = [4, 1]
        [[entity]]\nname = \"wren\"\nsprite = \"person\"\npos = [2, 1]\n";
    let person = "image = \"doll\"\ncell = [4, 4]
        [clip.idle_down]\nframes = \"0\"\n[clip.idle_side]\nframes = \"1\"\n[clip.idle_up]\nframes = \"1\"\n";
    let script = "local d = require('skald/dialogue')
        function start() d.start('wren') end
        function tick() if #d.choices() > 0 then d.choose(1) end end
        on('talk_end', function() over = true end)";
    let a = game(
        "ebene_reden",
        &[
            ("scenes/s.toml", scene),
            ("scripts/s.luau", script),
            ("sprites/person.toml", person),
            (
                "dialogue/cast.toml",
                "[Wren]\nname = \"Wren\"\nentity = \"wren\"\n[Hero]\nplayer = true\nentity = \"hero\"\n",
            ),
            (
                "dialogue/wren.talk",
                "== start\nWren (sad): Good evening. #time:0.4\n* Good evening. #time:0.4\n    -> end\n",
            ),
        ],
    );
    puppe::doll(&a);
    let mut g = Game::new(&a, "s", Default::default()).unwrap();
    let eye = g.eval("return canvas.at").unwrap();
    run(&mut g, &a, 120);
    let looks = |g: &mut Game, n: &str| g.eval(&format!("local e = world:find('{n}') return e.clip, e.flip")).unwrap();
    assert_eq!(g.eval("return over, canvas.at").unwrap(), format!("true {eye}"));
    assert_eq!(looks(&mut g, "hero"), "idle_side true");
    assert_eq!(looks(&mut g, "wren"), "idle_side false");
    g.eval("world:find('wren'):look(v2(2.5, 9))").unwrap();
    assert_eq!(looks(&mut g, "wren"), "idle_up false");
}
#[test]
fn a_figure_stands_in_a_scene_of_three_dimensions() {
    let scene = "[[entity]]\nname = \"doll\"\npos = [2, 1, 5]\nrot = [90, 0, 0]
        sprite = { image = \"doll\", facing = \"fixed\" }\n";
    let a = game("ebene_tief", &[("scenes/s.toml", scene), ("scripts/s.luau", "")]);
    puppe::doll(&a);
    let mut g = Game::new(&a, "s", Default::default()).unwrap();
    let leg = |g: &Game| {
        let w = g.world.borrow();
        w.bone2(w.find("doll").unwrap(), "leg").unwrap()
    };
    let (at, angle) = leg(&g);
    assert!(at.x == 2.0 && at.y > 1.0 && angle.abs() < 0.1, "{at} {angle}");
    // Das Bild steht quer, sein Rechts ist -z. Wie weit etwas davor liegt, zählt nicht
    g.eval(&format!("world:find('doll'):reach('aim', v3(7, {}, {}))", at.y, at.z - 3.0)).unwrap();
    run(&mut g, &a, 2);
    let (there, angle) = leg(&g);
    assert!(there.distance(at) < 1e-3 && (angle - 90.0).abs() < 1.0, "{there} {angle}");
    // Rumpf, Arm und Bein, der Handschuh ist versteckt
    let mut w = g.world.borrow_mut();
    assert_eq!(w.cards(&w.cam).map(|c| c.list.len()), Some(3));
    let id = w.find("doll").unwrap();
    w.get_mut(id).unwrap().visible = false;
    assert!(w.cards(&w.cam).is_none());
}
#[test]
fn pictures_and_tiles_come_from_packages_too() {
    let info = "title = \"t\"\nstart = \"s\"\n[packages]\nzoo = \"1\"\n";
    let scene = "[canvas]\n[[map]]\nname = \"ground\"\ntiles = \"doll\"\nrows = \"#\"\n[[entity]]\nsprite = \"doll\"\n";
    let files = [
        ("game.toml", info),
        ("scenes/s.toml", scene),
        ("scripts/s.luau", ""),
        ("packages/zoo/package.toml", "name = \"zoo\"\nversion = \"1.0.0\"\n"),
        ("packages/zoo/tiles/doll.toml", "size = 4\n[tile.rock]\nkey = \"#\"\nsolid = true\n"),
        ("packages/zoo/sprites/note.txt", ""),
    ];
    let a = game("ebene_paket", &files);
    puppe::doll(&a);
    let zoo = a.game.join("packages/zoo");
    std::fs::copy(a.game.join("sprites/doll.png"), zoo.join("tiles/doll.png")).unwrap();
    for end in ["png", "toml"] {
        let file = format!("sprites/doll.{end}");
        std::fs::rename(a.game.join(&file), zoo.join(&file)).unwrap();
    }
    let mut g = Game::new(&a, "s", Default::default()).unwrap();
    let tile = g.eval("return canvas:map('ground'):get(v2(0.1, 0.1))").unwrap();
    assert_eq!(tile.trim_matches('"'), "rock");
    assert!(a.shelf.get("doll").is_ok() && a.shelf.refresh().is_empty());
}
