mod support;

use skald_core::{
    assets::Assets,
    files::{self, Manifest, Pack, Packs, Workspace, Writer, walk},
    script::Game,
};
use support::{game, run};

#[test]
fn a_scene_whose_pack_is_still_on_its_way_waits_and_begins_when_it_is_there() {
    let files = [
        ("scenes/s.toml", ""),
        ("scripts/s.luau", "store.steps = 0 function tick() store.steps += 1 end"),
        ("scenes/t.toml", ""),
        ("scripts/t.luau", "store.there = true"),
    ];
    game("later_scene", &files);
    let root = std::env::temp_dir().join("skald_game_later_scene");
    let all = walk(&root);
    let to = root.join("packs");
    std::fs::create_dir_all(&to).unwrap();
    let mut base = Writer::new(&to, "base", None);
    for f in all {
        let name = f.strip_prefix(&root).unwrap().to_string_lossy().replace('\\', "/");
        base.add(&name, &std::fs::read(f).unwrap()).unwrap();
    }
    let mut cave = Writer::new(&to, "scene-t", None);
    cave.add("cache/cooked/rock.skm", b"a rock").unwrap();
    let packs = [base.finish().unwrap(), cave.finish().unwrap()].concat();
    let give = |n: &str| files::add(Pack::open(&to.join(n)).unwrap()).unwrap();
    files::mount(Packs::awaiting(&root, &Manifest { packs, ..Default::default() })).unwrap();
    files::finish();
    give("base.skp");

    let a = Assets::open(&Workspace::flat(&root), "t").unwrap();
    let mut g = Game::new(&a, "s", Default::default()).unwrap();
    run(&mut g, &a, 2);
    assert_eq!((g.lacks(), g.stands_still()), (None, false));
    g.eval("world:prepare('t')").unwrap();
    run(&mut g, &a, 3);
    assert_eq!((g.lacks().as_deref(), g.stands_still()), (Some("t"), false));
    assert_eq!(
        g.eval("return store.steps").unwrap().parse(),
        Ok(5.0),
        "the game goes on while a scene is only prepared"
    );
    g.eval("world:load('t')").unwrap();
    run(&mut g, &a, 3);
    assert_eq!((g.lacks().as_deref(), g.stands_still()), (Some("t"), true));
    assert_eq!(g.eval("return store.there == nil").unwrap(), "true");
    give("scene-t.skp");
    assert_eq!((g.lacks(), g.stands_still()), (None, false));
    run(&mut g, &a, 3);
    assert_eq!(g.eval("return store.there").unwrap(), "true");
    assert_eq!(g.world.borrow().scene_name, "t");
}
