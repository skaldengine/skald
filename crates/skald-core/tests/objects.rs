mod support;

use skald_core::{
    assets::Assets,
    scene::{PrefabDesc, SceneDesc},
    script::Game,
    world::{AttachTo, Follow, World},
};
use support::{game, run};

const WORM: &str = "model = \"worm\"\nbody = \"spine\"\nidle = \"calm\"\nradius = 0.3\nheight = 1\n";
const HOUSE: &str = r#"
[[object]]
name = "house"
model = "worm"
pos = [0, 0, 10]
rot = [90, 0, 0]
[[object]]
name = "house/lamp"
pos = [0, 2, 0]
light.power = 3
[[object]]
name = "house/lamp/moth"
model = "worm"
pos = [0, 0, -1]
sound = "bell"
"#;
const CART: &str = r#"
[[object]]
name = "cart"
pos = [0, 1, 0]
body = 200
collider = { shape = "box", size = [0.5, 0.2, 0.9] }
vehicle.power = 900
[[object]]
name = "cart/fl"
pos = [-0.6, 0, -0.7]
wheel = true
[[object]]
name = "cart/fr"
pos = [0.6, 0, -0.7]
wheel = true
[[object]]
name = "cart/bl"
pos = [-0.6, 0, 0.7]
wheel = true
[[object]]
name = "cart/br"
pos = [0.6, 0, 0.7]
wheel = true
"#;

fn world(name: &str, scene: &str, more: &[(&str, &str)]) -> (Assets, World) {
    let own = [("scenes/s.toml", scene), ("scripts/s.luau", ""), ("characters/worm.toml", WORM)];
    let files = [&own[..], more].concat();
    let a = game(name, &files);
    let w = Game::world(&a, "s").unwrap_or_else(|e| panic!("{e:#}"));
    (a, w)
}
fn seen(w: &World) -> Vec<String> {
    let name = |id: Option<u32>| id.and_then(|id| w.get(id)).map(|e| e.name.clone());
    let one = |e: &skald_core::world::Entity| {
        let link = w.tree.link(e.id);
        let round = |x: f32| (x * 1000.0).round() as i32;
        let (at, below) = (e.pos.to_array().map(round), link.local.pos.to_array().map(round));
        let below = link.parent.map(|_| below);
        let (up, light, sound) = (name(link.parent), e.light.is_some(), e.sound.is_some());
        format!("{} {at:?} {up:?} {below:?} {} {light} {sound} {:?}", e.name, link.active, w.whence(e))
    };
    let mut all: Vec<String> = w.entities.iter().map(one).collect();
    all.push(format!("{} carts", w.yard.carts.len()));
    all.sort();
    all
}
fn id(w: &World, name: &str) -> u32 {
    w.find(name).unwrap_or_else(|| panic!("there is no '{name}'"))
}

#[test]
fn a_scene_of_objects_is_a_tree_in_the_world() {
    let (_, mut w) = world("objects_tree", HOUSE, &[]);
    let [house, lamp, moth] = ["house", "house/lamp", "house/lamp/moth"].map(|n| id(&w, n));
    assert_eq!((w.tree.parent(moth), w.tree.parent(lamp), w.tree.parent(house)), (Some(lamp), Some(house), None));
    let at = w.get(moth).unwrap().pos;
    assert!(at.abs_diff_eq([-1.0, 2.0, 10.0].into(), 1e-4), "the moth is at {at}");
    w.get_mut(house).unwrap().pos.x = 5.0;
    w.settle();
    let at = w.get(moth).unwrap().pos;
    assert!(at.abs_diff_eq([4.0, 2.0, 10.0].into(), 1e-4), "the moth did not come along: {at}");
}

#[test]
fn what_is_switched_off_takes_its_children_with_it() {
    let (_, w) = world("objects_off", &HOUSE.replacen("name = \"house\"", "name = \"house\"\nactive = false", 1), &[]);
    assert!(["house", "house/lamp", "house/lamp/moth"].iter().all(|n| !w.tree.is_active(id(&w, n))));
}

#[test]
fn a_child_hangs_on_a_bone_or_in_a_hand() {
    let scene = |at: &str| {
        format!(
            "[[object]]\nname = \"worm\"\ncharacter = \"worm\"\n[[object]]\nname = \"worm/hat\"\nmodel = \"worm\"\n\
             at = \"{at}\"\n"
        )
    };
    for (game, bone) in [("objects_bone", "spine_2"), ("objects_bone_word", "bone:spine_2")] {
        let (_, w) = world(game, &scene(bone), &[]);
        let link = w.tree.link(id(&w, "worm/hat"));
        assert_eq!((link.parent, link.socket), (Some(id(&w, "worm")), AttachTo::Bone(2)));
    }
    let (_, w) = world("objects_hand", &scene("hand_l"), &[]);
    assert_eq!(w.tree.link(id(&w, "worm/hat")).socket, AttachTo::Hand(0));
    let files = [("scenes/s.toml", &*scene("tail")), ("scripts/s.luau", ""), ("characters/worm.toml", WORM)];
    let e = format!("{:#}", Game::world(&game("objects_no_bone", &files), "s").err().unwrap());
    assert!(e.contains("scenes/s.toml:4, object 'worm/hat': the figure 'worm' has no bone 'tail'"), "{e}");
}

#[test]
fn wheels_are_the_objects_below_the_vehicle() {
    let (a, w) = world("objects_cart", CART, &[]);
    assert_eq!((w.entities.len(), w.yard.carts.len()), (5, 1));
    let cart = &w.yard.carts[0];
    let wheels = ["cart/fl", "cart/fr", "cart/bl", "cart/br"].map(|n| id(&w, n));
    assert_eq!((cart.id, &cart.wheels[..]), (id(&w, "cart"), &wheels[..]));
    assert!(w.phys.cart(cart.id).is_some());
    drop(w);
    let mut g = Game::new(&a, "s", Default::default()).unwrap();
    run(&mut g, &a, 30);
    let w = g.world.borrow();
    let (cart, wheel) = (w.get(id(&w, "cart")).unwrap().pos, w.get(id(&w, "cart/fl")).unwrap().pos);
    assert!(cart.y < 0.9 && wheel.distance(cart) < 2.0, "the cart is at {cart}, its wheel at {wheel}");
}

#[test]
fn a_followed_tree_is_a_new_tree() {
    let all = format!("{HOUSE}{CART}");
    let (a, mut w) = world("objects_follow", &all, &[]);
    let mut f = Follow::adopt(&w);
    let texts = [
        all.replace("pos = [0, 0, 10]", "pos = [3, 0, 10]"),
        all.replace("pos = [0, 2, 0]", "pos = [0, 4, 1]"),
        all.replace("name = \"house/lamp/moth\"", "name = \"house/moth\""),
        all.replace("name = \"house/lamp\"", "name = \"house/lamp\"\nactive = false"),
        format!("[[object]]\nname = \"first\"\nmodel = \"worm\"\n{all}"),
        all.replace("model = \"worm\"\npos = [0, 0, 10]", "character = \"worm\"\npos = [0, 0, 10]"),
        HOUSE.into(),
        CART.into(),
        CART.replace("[-0.6, 0, -0.7]", "[-0.8, 0, -0.7]"),
        CART.replace("name = \"cart\"\n", "name = \"cart\"\nmodel = \"worm\"\n")
            .replace("0.5, 0.2, 0.9", "0.5, 0.3, 0.9"),
        all.replace("pos = [0, 2, 0]", "pos = [0, 4, 1]").replace("pos = [0, 0, -1]", "pos = [0, 1, -1]"),
        "[[object]]\nname = \"house\"\nmodel = \"worm\"\n".into(),
        all.clone(),
    ];
    for t in &texts {
        a.unsaved.replace([("scenes/s.toml".into(), t.as_str().into())].into());
        w.adapt(&a, &mut f, SceneDesc::load(&a, "s").unwrap()).unwrap();
        assert_eq!(seen(&w), seen(&Game::world(&a, "s").unwrap()), "after\n{t}");
    }
}

#[test]
fn a_child_changed_in_the_file_stands_where_the_file_says_below_a_parent_a_script_has_moved() {
    let (a, mut w) = world("objects_moved_parent", HOUSE, &[]);
    let mut f = Follow::adopt(&w);
    let house = id(&w, "house");
    w.get_mut(house).unwrap().pos.x = 9.0;
    w.settle();
    assert_eq!(w.get(id(&w, "house/lamp")).unwrap().pos.x, 9.0);
    let text = HOUSE.replace("light.power = 3", "light.power = 5");
    a.unsaved.replace([("scenes/s.toml".into(), text.into())].into());
    w.adapt(&a, &mut f, SceneDesc::load(&a, "s").unwrap()).unwrap();
    let from_file = Game::world(&a, "s").unwrap();
    let told = from_file.get(id(&from_file, "house/lamp")).unwrap().pos;
    let lamp = w.get(id(&w, "house/lamp")).unwrap().pos;
    assert!(lamp.distance(told) < 0.01, "the lamp is at {lamp}, the file says {told}");
    assert_eq!(w.get(house).unwrap().pos.x, 9.0);
    w.get_mut(house).unwrap().pos.x = 10.0;
    w.settle();
    assert!((w.get(id(&w, "house/lamp")).unwrap().pos.x - told.x - 1.0).abs() < 0.01);
}

#[test]
fn a_script_places_a_prefab_of_objects() {
    let post = "[root]\nmodel = \"worm\"\n[[object]]\nname = \"lamp\"\npos = [0, 2, 0]\nlight.power = 3\n";
    let (_, mut w) = world("objects_spawn", "preload = [\"post\"]\n", &[("prefabs/post.toml", post)]);
    let d: PrefabDesc = toml::from_str("prefab = \"post\"\nname = \"p\"\npos = [4, 0, 0]").unwrap();
    let root = w.spawn_prefab(&d).unwrap();
    let lamp = id(&w, "p/lamp");
    assert_eq!((w.tree.parent(lamp), w.tree.parent(root), w.find("p")), (Some(root), None, Some(root)));
    assert_eq!((&*w.get(root).unwrap().model, w.get(lamp).unwrap().pos.x), ("worm", 4.0));
    w.get_mut(root).unwrap().pos.x = 9.0;
    w.settle();
    assert_eq!(w.get(lamp).unwrap().pos.x, 9.0);
    w.remove(root);
    assert!(w.get(lamp).is_none());
}

#[test]
fn a_component_of_the_game_is_known_to_its_scenes() {
    let gate = "local Gate = component({ speed = slider(2, 0, 6, \"m/s\") })\nreturn Gate\n";
    let files = |scene: &'static str| {
        [
            ("scenes/s.toml", scene),
            ("scripts/s.luau", ""),
            ("scripts/components/gate.luau", gate),
            ("scripts/components/broken.luau", "return 3 +"),
        ]
    };
    let a = game("objects_known", &files("[[object]]\nname = \"yard\"\ngate.speed = 3\n"));
    let s = SceneDesc::load(&a, "s").unwrap();
    assert_eq!(s.entity[0].components["gate"]["speed"], 3);
    assert!(s.warnings.len() == 1 && s.warnings[0].contains("broken.luau"), "{:?}", s.warnings);
    let a = game("objects_unknown", &files("[[object]]\nname = \"yard\"\ngate.sped = 3\n"));
    let e = format!("{:#}", SceneDesc::load(&a, "s").unwrap_err());
    assert!(e.contains("scenes/s.toml:3: gate has no key 'sped', did you mean 'speed'?"), "{e}");
}

#[test]
fn a_component_called_like_one_of_the_engine_is_told_with_the_way_out() {
    let door = "local Door = component({ speed = 2 })\nreturn Door\n";
    let files = |scene: &'static str| {
        [("scenes/s.toml", scene), ("scripts/s.luau", ""), ("scripts/components/door.luau", door)]
    };
    let why = "But the engine already has a component 'door'. Rename scripts/components/door.luau";
    let a = game("objects_taken", &files("[[object]]\nname = \"gate\"\ndoor.speed = 3\n"));
    let e = format!("{:#}", SceneDesc::load(&a, "s").unwrap_err());
    assert!(e.contains("scenes/s.toml:3: door has no key 'speed'") && e.ends_with(why), "{e}");
    let a = game("objects_taken_script", &files("[[object]]\nname = \"gate\"\n"));
    let mut g = Game::new(&a, "s", Default::default()).unwrap();
    let e = format!("{:#}", g.eval("world:find('gate'):add('door', { speed = 3 })").unwrap_err());
    assert!(e.contains("door has no key 'speed'") && e.contains(why), "{e}");
}
