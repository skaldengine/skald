//! Bauwerke: Was seine Last kennt, steht mit einem Kratzer, und stürzt ein, wenn eine Stütze fehlt.
use super::hilfe::Yard;
use glam::Vec3;

const BRIDGE: &str = "[[entity]]\nname = \"bridge\"\nmodel = \"bridge\"\n\
                      collider = { shape = \"box\", size = [3, 0.2, 1], offset = [0, 3.2, 0] }\n";
/// Den zweiten Würfel des rechten Pfeilers herausschlagen
const PIER: &str = "world:find('bridge'):smash(v3(2.5, 0.75, 0.3), v3(0, 0, -6000), 0.4)";

fn places(y: &Yard) -> Vec<Vec3> {
    y.g.world.borrow().wrecks.list.values().flat_map(|w| w.places()).collect()
}
#[test]
fn a_bridge_comes_down_when_one_of_its_piers_is_gone() {
    let mut y = Yard::new("bridge", BRIDGE);
    y.run(0.1);
    y.eval(PIER);
    y.run(0.05);
    let left = y.num("world:find('bridge').standing");
    assert!(left > 0.6, "it creaks before it falls, {left} stands");
    y.run(3.0);
    let left = y.num("world:find('bridge').standing");
    assert!(left < 0.6, "{left} of the bridge still stands");
    assert!(y.num("log.collapse") >= 1.0);
    // Was fiel, bleibt liegen, auch nach langer Zeit
    let many = places(&y).len();
    y.run(60.0);
    assert_eq!(places(&y).len(), many, "rubble of a building disappeared");
}
#[test]
fn a_bridge_shrugs_off_a_small_blow() {
    let mut y = Yard::new("bridge_scratch", BRIDGE);
    y.run(0.1);
    y.eval("world:find('bridge'):smash(v3(2.5, 2.9, 0.25), v3(0, 0, -300), 0.2)");
    y.run(3.0);
    assert_eq!((y.num("world:find('bridge').standing"), y.num("log.collapse")), (1.0, 0.0));
}
#[test]
fn rubble_lies_where_it_lay_after_loading() {
    let mut y = Yard::new("bridge_saved", BRIDGE);
    y.run(0.1);
    y.eval(PIER);
    y.run(8.0);
    let was = places(&y);
    let stood = y.num("world:find('bridge').standing");
    assert!(was.iter().any(|p| p.y < 0.6));
    y.reload();
    y.run(0.5);
    let now = places(&y);
    assert_eq!((now.len(), y.num("world:find('bridge').standing")), (was.len(), stood));
    let far = was.iter().zip(&now).map(|(a, b)| a.distance(*b)).fold(0.0, f32::max);
    assert!(far < 0.1, "a piece moved {far} m while loading");
    assert_eq!(y.num("log.collapse"), 0.0);
}
#[test]
fn the_same_blow_brings_a_bridge_down_the_same_way() {
    let run = |name: &str| {
        let mut y = Yard::new(name, BRIDGE);
        y.run(0.1);
        y.eval(PIER);
        y.run(3.0);
        places(&y)
    };
    assert!(run("bridge_a") == run("bridge_b"));
}
