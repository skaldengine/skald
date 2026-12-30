#[allow(dead_code)]
mod support;

use skald_core::{assets::Assets, script::Game};
use skald_render::{I_SHEER, I_UNSEEN, Instance};
use std::{collections::HashMap, sync::Arc};
use support::{game, run};

const MODELS: [&str; 10] = ["shell", "tyre", "saddle", "rim", "driver", "panes", "lamp", "nose", "flag", "tassel"];
const CAR: &str = r#"
preset = "gt"
model = "shell"
[front]
wheel = "tyre"
caliper = "saddle"
[rear]
wheel = "tyre"
[cabin]
wheel = "rim"
driver = "driver"
glass = "panes"
[lamps]
brake = "lamp"
[[part]]
name = "nose"
model = "nose"
side = "front"
"#;
const START: &str = r#"
a = world:spawn({ car = "coupe", pos = v3(0, 1, 0) })
b = world:spawn({ car = "coupe", pos = v3(9, 1, 0) })
flag = world:spawn({ model = "flag" })
flag.parent = a
tassel = world:spawn({ model = "tassel" })
tassel.parent = flag
"#;

fn stage(name: &str) -> (Assets, Game) {
    let files = [("scenes/s.toml", "preload = [\"coupe\"]\n"), ("scripts/s.luau", START), ("cars/coupe.toml", CAR)];
    let mut a = game(name, &files);
    a.models.extend(MODELS.map(|m| (m.to_string(), Arc::new(Default::default()))));
    let mut g = Game::new(&a, "s", Default::default()).unwrap();
    run(&mut g, &a, 2);
    (a, g)
}
fn seen(g: &Game, view: usize) -> Vec<Instance> {
    let mesh: HashMap<String, u32> = MODELS.iter().zip(0..).map(|(m, k)| (m.to_string(), k)).collect();
    let mut w = g.world.borrow_mut();
    w.look_through(view);
    let all = w.view(&mesh, &Default::default()).instances;
    w.look_through(view);
    assert_eq!(all.len(), 26, "everything stays in the list, for shadows and reflections");
    all
}
fn names(all: &[Instance], which: impl Fn(&Instance) -> bool) -> Vec<&'static str> {
    let mut found: Vec<_> = all.iter().filter(|i| which(i)).map(|i| MODELS[i.mesh as usize]).collect();
    found.sort_unstable();
    found
}
fn gone(g: &Game, view: usize) -> Vec<&'static str> {
    names(&seen(g, view), |i| i.flags & I_UNSEEN != 0)
}
fn sheer(g: &Game, view: usize, share: f32) -> Vec<&'static str> {
    names(&seen(g, view), |i| i.flags & I_SHEER != 0 && (i.dissolve + share).abs() < 1e-5)
}

#[test]
fn a_hidden_car_takes_everything_that_belongs_to_it_out_of_one_picture() {
    let (a, mut g) = stage("hidden_car");
    assert!(gone(&g, 0).is_empty());
    g.eval("cam:split(2) cam:view(1):hide(a)").unwrap();
    run(&mut g, &a, 1);
    let whole = [
        "driver", "flag", "lamp", "nose", "panes", "rim", "saddle", "saddle", "shell", "tassel", "tyre", "tyre",
        "tyre", "tyre",
    ];
    assert_eq!(gone(&g, 0), whole);
    assert!(gone(&g, 1).is_empty(), "the second player still sees the car");
    g.eval("cam:view(1):hide(a, false) cam:view(2):hide(flag)").unwrap();
    assert!(gone(&g, 0).is_empty());
    assert_eq!(gone(&g, 1), ["flag", "tassel"]);
}
#[test]
fn from_the_seat_only_driver_and_windows_are_missing() {
    let (a, mut g) = stage("hidden_seat");
    g.eval("cam:split(2) a.car:sit(1, true)").unwrap();
    run(&mut g, &a, 2);
    assert_eq!(gone(&g, 0), ["driver", "panes"]);
    assert!(gone(&g, 1).is_empty());
}
#[test]
fn the_body_of_a_car_can_go_alone() {
    let (a, mut g) = stage("hidden_body");
    g.eval("a.unseen = true").unwrap();
    run(&mut g, &a, 1);
    assert_eq!(gone(&g, 0), ["shell"]);
}
#[test]
fn a_share_fades_a_thing_in_one_picture_only() {
    let (a, mut g) = stage("hidden_share");
    g.eval("cam:split(2) cam:view(2):hide(flag, 0.4)").unwrap();
    run(&mut g, &a, 1);
    assert_eq!(sheer(&g, 1, 0.4), ["flag", "tassel"]);
    assert!(gone(&g, 1).is_empty() && names(&seen(&g, 0), |i| i.dissolve != 0.0).is_empty());
    g.eval("cam:view(2):hide(a, 0.7)").unwrap();
    assert_eq!(sheer(&g, 1, 0.7).len(), 14, "the larger of two shares counts");
    g.eval("cam:view(2):hide(a, 0) cam:view(2):hide(flag, 1)").unwrap();
    assert!(names(&seen(&g, 1), |i| i.dissolve != 0.0).is_empty());
    assert_eq!(gone(&g, 1), ["flag", "tassel"]);
    for wrong in ["1.5", "-0.1", "0 / 0", "'half'"] {
        let told = g.eval(&format!("cam:hide(flag, {wrong})")).unwrap_err().to_string();
        assert!(told.contains("cam:hide: "), "{told}");
    }
}
