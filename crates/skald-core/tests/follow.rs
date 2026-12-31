mod support;

use skald_core::{
    assets::Assets,
    scene::SceneDesc,
    script::Game,
    world::{Follow, World},
};
use support::game;

const SCENE: &str = "
[[entity]]
name = \"a\"
model = \"worm\"
collider = { shape = \"sphere\", size = [0.5] }
[[entity]]
name = \"b\"
model = \"worm\"
pos = [1, 0, 0]
[[place]]
model = \"worm\"
rows = \"\"\"
1 2 3
4 5 6
7 8 9
\"\"\"
[[scatter]]
models = [\"worm\"]
count = 20
[[light]]
pos = [0, 2, 0]
";
fn seen(w: &World) -> Vec<String> {
    let mut v: Vec<String> = (w.entities.iter())
        .map(|e| {
            let from = w.whence(e);
            let solid = e.body.as_ref().map(|b| (b.on, b.desc.shape.clone(), b.at.0));
            let at = format!("{:?} {:?} {:?}", e.pos, e.rot, e.scale);
            format!("{} {} {at} {} {:?} {solid:?} {from:?}", e.name, e.model, e.glow, e.parts)
        })
        .collect();
    v.extend(w.fields.iter().flat_map(|f| f.seeds.iter().map(|s| format!("{:?} {:?} {}", f.looks, s.pos, s.scale))));
    v.push(format!("{:?} {:?}", w.scene.light, w.phys.count()));
    v.sort();
    v
}
fn publish(a: &Assets, text: &str) {
    a.unsaved.replace([("scenes/s.toml".into(), text.into())].into());
}

#[test]
fn a_followed_world_is_a_new_world() {
    let a = game("follow", &[("scenes/s.toml", SCENE), ("scripts/s.luau", "")]);
    let mut w = Game::world(&a, "s").unwrap();
    let mut f = Follow::adopt(&w);
    let texts = [
        SCENE.replace("pos = [1, 0, 0]", "pos = [3, 0, 0]\nglow = 2"),
        SCENE.replace("pos = [1, 0, 0]", "pos = [1, 0, 0]\nparts.door = { move = [0, 3, 0] }"),
        SCENE.replace("4 5 6\n", ""),
        SCENE.replace("4 5 6\n", "4 5 6 90\n1 1 1\n2 2 2\n"),
        SCENE.replace("name = \"a\"\n", "name = \"c\"\nscale = 3\n"),
        SCENE.replace("[[place]]", "[[entity]]\nmodel = \"worm\"\n[[place]]\nglow = 1"),
        SCENE.replace("count = 20", "count = 5"),
        SCENE.replace("count = 20", "count = 5\n[[scatter]]\nmodels = [\"worm\"]\ncount = 7"),
        SCENE.replace("count = 20", "count = 5\ncollide = 0.2"),
        SCENE.replace("count = 20", "count = 5\nrt_detail = 0.1"),
        SCENE.split("[[place]]").next().unwrap().into(),
        "[[light]]\n".into(),
        SCENE.into(),
    ];
    for t in &texts {
        publish(&a, t);
        w.adapt(&a, &mut f, SceneDesc::load(&a, "s").unwrap()).unwrap();
        let new = Game::world(&a, "s").unwrap();
        assert_eq!(seen(&w), seen(&new), "after\n{t}");
    }
}
#[test]
fn scattered_copies_know_how_fine_their_shape_for_rays_is() {
    let a = game("follow_rays", &[("scenes/s.toml", SCENE), ("scripts/s.luau", "")]);
    let copies = |line: &str| {
        let own = format!("count = 20\n{line}[[scatter]]\nmodels = [\"worm\"]\ncount = 9\ncollide = 0.2\n{line}");
        publish(&a, &SCENE.replace("count = 20\n", &own));
        let w = Game::world(&a, "s").unwrap();
        let solid: Vec<f32> = w.entities.iter().skip(2).filter(|e| e.body.is_some()).map(|e| e.rt_detail).collect();
        (w.fields.iter().map(|f| f.looks.rt_detail).collect::<Vec<_>>(), solid, seen(&w))
    };
    let usual = copies("");
    assert_eq!(usual, copies("rt_detail = 1\n"));
    assert!(usual.0 == [1.0] && !usual.1.is_empty() && usual.1.iter().all(|d| *d == 1.0), "{usual:?}");
    let rough = copies("rt_detail = 0.05\n");
    assert_eq!((rough.0, rough.1), (vec![0.05], vec![0.05; usual.1.len()]));
}
#[test]
fn what_stays_is_not_made_again() {
    let a = game("follow_little", &[("scenes/s.toml", SCENE), ("scripts/s.luau", "")]);
    let mut w = Game::world(&a, "s").unwrap();
    let mut f = Follow::adopt(&w);
    let ids: Vec<u32> = w.entities.iter().map(|e| e.id).collect();
    publish(&a, &SCENE.replace("pos = [1, 0, 0]", "pos = [3, 0, 0]").replace("7 8 9", "7 7 7"));
    let d = w.adapt(&a, &mut f, SceneDesc::load(&a, "s").unwrap()).unwrap();
    assert_eq!((d.made, d.gone, d.kept), (0, 0, 2));
    assert_eq!(w.entities.iter().map(|e| e.id).collect::<Vec<_>>(), ids);
}
#[test]
fn a_mistake_costs_only_itself() {
    let a = game("follow_mistake", &[("scenes/s.toml", SCENE), ("scripts/s.luau", "")]);
    let mut w = Game::world(&a, "s").unwrap();
    let (mut f, n) = (Follow::adopt(&w), w.entities.len());
    publish(&a, &SCENE.replacen("model = \"worm\"", "model = \"nothing\"", 1));
    let e = w.adapt(&a, &mut f, SceneDesc::load(&a, "s").unwrap()).unwrap_err();
    assert!(format!("{e:#}").contains("nothing"), "{e:#}");
    assert_eq!(w.entities.len(), n - 1);
    publish(&a, &SCENE.replace("pos = [1, 0, 0]", "light = { range = 0 }"));
    let e = w.adapt(&a, &mut f, SceneDesc::load(&a, "s").unwrap()).unwrap_err();
    assert!(format!("{e:#}").contains("range"), "{e:#}");
    publish(&a, SCENE);
    w.adapt(&a, &mut f, SceneDesc::load(&a, "s").unwrap()).unwrap();
    assert_eq!(w.entities.len(), n);
}
#[test]
fn steps_of_the_game_follow() {
    let ink = "float3 screen(Pixel p, Values v) { return p.color; }\n";
    let files = [("scenes/s.toml", SCENE), ("scripts/s.luau", ""), ("shaders/ink.slang", ink)];
    let a = game("follow_shader", &files);
    let mut w = Game::world(&a, "s").unwrap();
    let mut f = Follow::adopt(&w);
    publish(&a, &format!("{SCENE}[[screen]]\nshader = \"ink\"\nstrength = 0.5\n"));
    w.adapt(&a, &mut f, SceneDesc::load(&a, "s").unwrap()).unwrap();
    assert_eq!(w.screen_strength("ink").unwrap(), 0.5);
    let broken = "struct Values {\n double a;\n};\nvoid surface(inout Surface s, Point p, Values v) {}\n";
    let dir = support::place("follow_shader").join("games/t/shaders");
    std::fs::write(dir.join("pulse.slang"), broken).unwrap();
    publish(&a, &SCENE.replace("pos = [1, 0, 0]", "pos = [3, 0, 0]"));
    let e = w.adapt(&a, &mut f, SceneDesc::load(&a, "s").unwrap()).unwrap_err();
    assert!(format!("{e:#}").contains("pulse"), "{e:#}");
    assert_eq!(w.get(w.find("b").unwrap()).unwrap().pos.x, 3.0);
    assert!(w.screen_strength("ink").is_err());
}
const YARD: &str = "
[[entity]]
name = \"post\"
model = \"worm\"
pos = [4, 3, 0]
[[entity]]
name = \"cart\"
model = \"worm\"
mass = 100
collider = { shape = \"box\", size = [1, 0.5, 2] }
[[rope]]
name = \"line\"
from = [0, 3, 0]
to = [0, 0, 0]
b = \"post\"
[[vehicle]]
body = \"cart\"
wheel = [{ model = \"worm\", at = [-1, 0, 1] }, { model = \"worm\", at = [1, 0, 1] }]
[[volume]]
name = \"wind\"
size = [1, 1, 1]
wind = [3, 0, 0]
";
#[test]
fn the_yard_follows() {
    let a = game("follow_yard", &[("scenes/s.toml", YARD), ("scripts/s.luau", "")]);
    let mut w = Game::world(&a, "s").unwrap();
    let mut f = Follow::adopt(&w);
    let look = |w: &World| {
        let v: Vec<_> = w.yard.volumes.iter().map(|v| format!("{:?}", v.desc)).collect();
        (seen(w), v, w.yard.carts.len())
    };
    let texts = [
        format!("# a line more\n{YARD}"),
        YARD.replace("pos = [4, 3, 0]", "pos = [5, 2, 0]"),
        YARD.replace("from = [0, 3, 0]", "from = [1, 3, 0]\nslack = 1.3"),
        YARD.replace("[{ model = \"worm\", at = [-1, 0, 1] }, ", "["),
        YARD.replace("wind = [3, 0, 0]", "wind = [0, 0, 9]"),
        YARD.split("[[rope]]").next().unwrap().into(),
        YARD.into(),
    ];
    for t in &texts {
        publish(&a, t);
        w.adapt(&a, &mut f, SceneDesc::load(&a, "s").unwrap()).unwrap();
        assert_eq!(look(&w), look(&Game::world(&a, "s").unwrap()), "after\n{t}");
    }
    let ids = |w: &World| w.entities.iter().map(|e| e.id).collect::<Vec<_>>();
    let (before, line) = (ids(&w), w.entities.iter().find(|e| e.tags.iter().any(|t| t == "line")).unwrap());
    assert!(line.origin.as_ref().is_some_and(|o| o.kind == skald_core::scene::ThingKind::Rope));
    publish(&a, &format!("\n{}", YARD.replace("size = [1, 1, 1]", "size = [2, 1, 1]")));
    w.adapt(&a, &mut f, SceneDesc::load(&a, "s").unwrap()).unwrap();
    assert_eq!(ids(&w), before);
}
#[test]
fn zones_follow() {
    let yard = "[[entity]]\nname = \"well\"\ncollider = { shape = \"box\", size = [1, 1, 1] }\n\
                [[water]]\npos = [0, 1, 0]\nsize = [4, 4]\n";
    let zone = "[[zone]]\nscene = \"yard\"\npos = [0, 0, 0]\nsize = [20, 20]\nnear = 60\n";
    let a = game("follow_zones", &[("scenes/s.toml", zone), ("scenes/yard.toml", yard), ("scripts/s.luau", "")]);
    let mut w = Game::world(&a, "s").unwrap();
    let mut f = Follow::adopt(&w);
    let texts = [
        zone.replace("pos = [0, 0, 0]", "pos = [5, 0, 0]"),
        format!("{zone}[[water]]\npos = [9, 2, 0]\nsize = [2, 2]\n"),
        String::new(),
        zone.into(),
    ];
    for t in &texts {
        publish(&a, t);
        w.adapt(&a, &mut f, SceneDesc::load(&a, "s").unwrap()).unwrap();
        let new = Game::world(&a, "s").unwrap();
        assert_eq!(seen(&w), seen(&new), "after\n{t}");
        let wet = |w: &World| (w.zones.len(), w.water.list.len());
        assert_eq!(wet(&w), wet(&new), "after\n{t}");
    }
}
#[test]
fn a_wood_keeps_off_a_track_and_follows_it() {
    let land =
        "size = 256\nseed = 1\nbase = 5\n[[ground]]\nname = \"soil\"\nmaterial = {}\n[[biome]]\nfile = \"wood\"\n";
    let wood = "[[plant]]\nname = \"pine\"\nmodels = [\"worm\"]\nspacing = 4\ncollide = 0.3\nfar = 900\n";
    let ring = |z: i32| {
        let points = [(-60, -50), (60, -50), (75, 20), (0, 60), (-75, 20)].map(|p| format!("{} {}\n", p.0, p.1 + z));
        format!("width = 8\ncolumns = \"x z\"\npoints = \"\"\"\n{}\"\"\"\n", points.concat())
    };
    let scene = "land = \"l\"\ntrack = \"ring\"\n";
    let files = [
        ("scenes/s.toml", scene),
        ("scripts/s.luau", ""),
        ("lands/l.toml", land),
        ("biomes/wood.toml", wood),
        ("tracks/ring.toml", &ring(0)),
    ];
    let a = game("follow_wood", &files);
    let missing = |w: &World| {
        let (s, half) = (w.scape.as_ref().unwrap(), glam::Vec2::splat(128.0));
        let road = w.garage.as_ref().unwrap().road().unwrap();
        let all = s.country.flora.plants(&s.country.land, -half, half, 0.0, &Default::default());
        for p in &all {
            let past = road.outside(p.pos.x, p.pos.z);
            assert!(!s.grows(p) || past > 0.0, "a tree stands {past} m beside the verge, at {}", p.pos);
            assert!(s.grows(p) || past < 0.4, "a tree is missing {past} m beside the verge, at {}", p.pos);
        }
        all.iter().filter(|p| !s.grows(p)).map(|p| p.id).collect::<Vec<_>>()
    };
    let mut w = Game::world(&a, "s").unwrap();
    let mut f = Follow::adopt(&w);
    let first = missing(&w);
    a.unsaved.replace([("tracks/ring.toml".into(), ring(25).as_str().into())].into());
    w.adapt(&a, &mut f, a.scene("s").unwrap()).unwrap();
    let second = missing(&w);
    assert!(first.len() > 40 && second.len() > 40 && first != second, "{} and {}", first.len(), second.len());
    assert_eq!(second, missing(&Game::world(&a, "s").unwrap()));
}
#[test]
fn cars_follow() {
    let scene = "[[entity]]\nname = \"one\"\ncar = \"own\"\n\
                 [[entity]]\nname = \"post\"\nmodel = \"worm\"\npos = [6, 0, 0]\n";
    let car = "preset = \"gt\"\n[front]\nwheel = \"worm\"\n[rear]\nwheel = \"worm\"\n";
    let a = game("follow_autos", &[("scenes/s.toml", scene), ("cars/own.toml", car), ("scripts/s.luau", "")]);
    let mut w = Game::world(&a, "s").unwrap();
    let mut f = Follow::adopt(&w);
    let texts = [
        scene.replace("pos = [6, 0, 0]", "pos = [7, 0, 0]"),
        scene.replace("name = \"one\"\n", "name = \"one\"\npos = [3, 0, 0]\n"),
        scene.split("[[entity]]\nname = \"post\"").next().unwrap().into(),
        scene.into(),
    ];
    let post = w.find("post");
    for (i, t) in texts.iter().enumerate() {
        publish(&a, t);
        w.adapt(&a, &mut f, SceneDesc::load(&a, "s").unwrap()).unwrap();
        assert_eq!(seen(&w), seen(&Game::world(&a, "s").unwrap()), "after\n{t}");
        let one = w.find("one").and_then(|id| w.car(id)).expect("the car is gone");
        assert_eq!(one.things().count(), 4);
        assert!(i > 1 || w.find("post") == post);
    }
}
