#[allow(dead_code)]
mod support;

use skald_core::{assets::Assets, script::Game};
use support::{game, run};

fn begin(name: &str, scene: &str, more: &[(&str, &str)]) -> (Assets, Game) {
    let files = [&[("scenes/s.toml", scene), ("scripts/s.luau", "")][..], more].concat();
    let a = game(name, &files);
    let mut g = Game::new(&a, "s", Default::default()).unwrap();
    run(&mut g, &a, 1);
    (a, g)
}
fn seen(g: &Game) -> Vec<([f32; 3], f32)> {
    let v = g.world.borrow().view(&Default::default(), &Default::default());
    v.mists.iter().map(|m| (m.pos.map(|p| (p * 100.0).round() / 100.0), m.density)).collect()
}
fn wrong(g: &mut Game, code: &str) -> String {
    format!("{:#}", g.eval(code).expect_err(code))
}

#[test]
fn a_script_makes_mist_moves_it_thins_it_out_and_takes_it_away() {
    let (a, mut g) = begin("mist_life", "[[mist]]\npos = [1, 0, 0]\ndensity = 0.01\n", &[]);
    g.eval("puff = world:spawn({ pos = v3(0, 2, 0), mist = { pos = v3(0, 0, -1), density = 0.2 } })").unwrap();
    assert_eq!(seen(&g), [([1.0, 0.0, 0.0], 0.01), ([0.0, 2.0, -1.0], 0.2)]);
    g.eval("puff.pos = v3(5, 0, 0) puff:rotate(90)").unwrap();
    run(&mut g, &a, 1);
    assert_eq!(seen(&g)[1], ([4.0, 0.0, 0.0], 0.2));
    let told = g.eval("local m = puff:mist({ density = 0.05 }) return m.density, m.pos[3], m.shape").unwrap();
    assert!(told.starts_with("0.05") && told.ends_with("-1 ellipsoid"), "{told}");
    assert_eq!(seen(&g)[1].1, 0.05);
    g.eval("puff.visible = false").unwrap();
    assert_eq!(seen(&g).len(), 1);
    g.eval("puff.visible = true puff:mist({ density = 0 })").unwrap();
    assert_eq!(seen(&g).len(), 1);
    g.eval("puff:mist({ density = 1 }) puff:mist(false)").unwrap();
    assert_eq!((seen(&g).len(), g.eval("return puff:mist() == nil").unwrap()), (1, "true".into()));
    g.eval("puff:mist({ size = v3(1, 1, 1) }) puff:remove()").unwrap();
    run(&mut g, &a, 2);
    assert_eq!(seen(&g), [([1.0, 0.0, 0.0], 0.01)]);
}

#[test]
fn a_wrong_key_says_what_there_is() {
    let (_, mut g) = begin("mist_wrong", "", &[("prefabs/hut.toml", "[[entity]]\nname = \"a\"\n")]);
    g.eval("puff = world:spawn({ mist = {} })").unwrap();
    let why = wrong(&mut g, "puff:mist({ densty = 1 })");
    assert!(why.contains("e:mist") && why.contains("densty") && why.contains("density"), "{why}");
    assert!(wrong(&mut g, "puff:mist(3)").contains("expected a table or false"));
    assert!(wrong(&mut g, "world:spawn({ mist = { densty = 1 } })").contains("densty"));
    let why = wrong(&mut g, "world:spawn({ prefab = 'hut', mist = {} })");
    assert!(why.contains("cannot be set for a whole prefab"), "{why}");
    assert_eq!(seen(&g).len(), 1);
}

#[test]
fn a_flat_scene_has_no_mist() {
    let (_, mut g) = begin("mist_flat", "[canvas]\n", &[]);
    assert!(wrong(&mut g, "world:spawn({ mist = {} })").contains("mist belongs to 3D scenes"));
    g.eval("spot = world:spawn({ name = 'spot' })").unwrap();
    assert!(wrong(&mut g, "spot:mist({})").contains("mist belongs to 3D scenes"));
}

#[test]
fn a_file_says_mist_in_a_row_of_its_own() {
    let files = [("scenes/s.toml", "[[entity]]\nname = \"a\"\nmist = {}\n"), ("scripts/s.luau", "")];
    let a = game("mist_file", &files);
    let why = format!("{:#}", Game::new(&a, "s", Default::default()).err().unwrap());
    assert!(why.contains("[[mist]]"), "{why}");
}

#[test]
fn a_component_of_the_game_that_is_called_mist_stays_one() {
    let own = "return component({ thick = 3 })\n";
    let (_, mut g) = begin("mist_own", "", &[("scripts/components/mist.luau", own)]);
    let thick = g.eval("e = world:spawn({ mist = { thick = 5 } }) return e:get('mist').thick").unwrap();
    assert_eq!((thick.as_str(), seen(&g).len()), ("5", 0));
}

#[test]
fn a_copy_and_a_saved_game_have_the_mist() {
    let (a, mut g) = begin("mist_saved", "[[entity]]\nname = \"chest\"\nsave = true\nlight = {}\n", &[]);
    g.eval(
        "world:find('chest'):mist({ density = 0.3 })
         gone = world:spawn({ name = 'gone', save = true, mist = {} }) gone:mist(false)
         puff = world:spawn({ name = 'puff', save = true, mist = { density = 0.1 } }) puff:mist({ density = 0.2 })
         puff:copy({ pos = v3(9, 0, 0) })",
    )
    .unwrap();
    run(&mut g, &a, 2);
    let old = seen(&g);
    assert_eq!(old, [([0.0; 3], 0.3), ([0.0; 3], 0.2), ([9.0, 0.0, 0.0], 0.2)]);
    let store = g.world.borrow_mut().kept(true);
    let mut g = Game::new(&a, "s", store).unwrap();
    run(&mut g, &a, 1);
    let of = |g: &mut Game, name: &str| {
        g.eval(&format!("local m = world:find('{name}'):mist() return m and m.density > 0.15")).unwrap()
    };
    assert_eq!(["chest", "puff", "gone"].map(|name| of(&mut g, name)), ["true", "true", "nil"]);
}

#[test]
fn of_many_the_nearest_to_the_camera_are_drawn() {
    let (a, mut g) = begin("mist_many", "", &[]);
    g.eval("for k = 1, 60 do world:spawn({ pos = v3(k * 20, 0, 0), mist = { density = 0.2 } }) end").unwrap();
    for (eye, least, most) in [("0, 0, 0", 20.0, 640.0), ("1220, 0, 0", 580.0, 1200.0)] {
        g.eval(&format!("cam.pos = v3({eye}) cam.target = v3({eye}) + v3(0, 0, -1)")).unwrap();
        run(&mut g, &a, 1);
        let all = seen(&g);
        assert!(all.len() == 32 && all.iter().all(|m| (least..=most).contains(&m.0[0])), "{all:?}");
        assert_eq!(all.iter().filter(|m| m.1 == 0.2).count(), 24);
    }
}
