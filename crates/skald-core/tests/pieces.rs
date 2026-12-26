mod support;

use skald_core::{assets::Assets, script::Game, world::World};
use skald_work::count_pieces;
use std::time::Duration;
use support::{game, run};

const HALL: &str = r#"
[nav]
area = [-20, -20, 20, 20]
[nav.air]
low = [-8, 0, -8]
high = [8, 6, 8]
[[nav.agent]]
name = "small"
[[nav.agent]]
name = "wide"
radius = 0.9
[[entity]]
name = "floor"
pos = [0, -0.5, 0]
collider = { shape = "box", size = [40, 1, 40] }
[[entity]]
name = "wall"
pos = [3, 1, 2]
collider = { shape = "box", size = [6, 2, 0.5] }
[[entity]]
name = "vine"
character = "vine"
pos = [-4, 0, 1]
[[place]]
model = "worm"
collider = { shape = "box", size = [1, 1, 1] }
rows = '''
6 0 6
-6 0 6 45
6 0 -6
-6 0 -6 90
'''
[[scatter]]
models = ["worm"]
count = 60
radius = [2, 15]
collide = 0.3
[[scatter]]
models = ["worm"]
count = 200
radius = [2, 18]
[[zone]]
scene = "yard"
pos = [0, 0, -40]
size = [20, 20]
near = 80
"#;
const YARD: &str = r#"
[[entity]]
name = "well"
collider = { shape = "box", size = [1, 1, 1] }
[[scatter]]
models = ["worm"]
count = 30
radius = [2, 9]
collide = 0.2
"#;
const VINE: &str = "model = \"worm\"\nbody = \"spine\"\nidle = \"calm\"\nradius = 0.3\nheight = 1\n";

fn hall(name: &str) -> Assets {
    game(
        name,
        &[
            ("scenes/s.toml", ""),
            ("scripts/s.luau", ""),
            ("scenes/t.toml", HALL),
            ("scripts/t.luau", ""),
            ("scenes/yard.toml", YARD),
            ("characters/vine.toml", VINE),
        ],
    )
}
fn things(w: &World) -> Vec<String> {
    let bits = |v: [f32; 3]| v.map(f32::to_bits);
    let one = |e: &skald_core::world::Entity| {
        let on = e.body.as_ref().map(|b| b.on);
        format!("{} {} {} {:x?} {:x?} {on:?}", e.id, e.name, e.model, bits(e.pos.into()), bits(e.scale.into()))
    };
    let grown = w.fields.iter().flat_map(|f| f.seeds.iter().map(|s| format!("{s:?}")));
    w.entities.iter().map(one).chain(grown).collect()
}

#[test]
fn a_world_made_in_pieces_is_the_same_to_the_last_bit() {
    let (a, b) = (hall("pieces_whole"), hall("pieces_cut"));
    let whole = World::new(&a, "t", a.scene("t").unwrap(), 7).unwrap();
    let (cut, n) = count_pieces(Duration::ZERO, World::rise(&b, "t", b.scene("t").unwrap(), 7));
    let cut = cut.unwrap();
    assert!(n > 50, "only {n} pieces");
    let (one, two) = (things(&whole), things(&cut));
    assert!(one.len() > 200 && one.iter().any(|t| t.contains(" well ")), "{one:?}");
    assert_eq!(one, two);
    assert_eq!(whole.phys.count(), cut.phys.count());
    let (one, two) = (whole.ai.nav.as_ref().unwrap(), cut.ai.nav.as_ref().unwrap());
    assert_eq!((one.nets.len(), one.built.1), (2, 0));
    for (one, two) in one.nets.iter().zip(&two.nets) {
        let slots = one.mesh.tiles().len();
        assert!(one.mesh.count() == slots && slots >= 9, "{} of {slots}", one.mesh.count());
        assert_eq!(two.mesh.tiles(), one.mesh.tiles());
        (0..slots).for_each(|k| assert_eq!(one.mesh.tile(k), two.mesh.tile(k), "tile {k}"));
    }
    let (one, two) = (one.sky.as_ref().unwrap(), two.sky.as_ref().unwrap());
    assert!(one.air.chunks() > 0 && one.air.bytes() == two.air.bytes());
}

#[test]
fn a_prepared_scene_goes_on_like_one_that_was_not() {
    let play = |name: &str, prepare: bool| {
        let a = hall(name);
        let mut g = Game::new(&a, "s", Default::default()).unwrap();
        if prepare {
            g.eval("world:prepare('t')").unwrap();
        }
        run(&mut g, &a, 5);
        g.eval("world:load('t')").unwrap();
        run(&mut g, &a, 40);
        assert_eq!(g.world.borrow().scene_name, "t");
        things(&g.world.borrow())
    };
    assert_eq!(play("pieces_prepared", true), play("pieces_loaded", false));
}
