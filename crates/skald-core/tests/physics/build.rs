use super::support::Yard;
use glam::Vec3;

const BRIDGE: &str = "[[entity]]\nname = \"bridge\"\nmodel = \"bridge\"\n\
                      collider = { shape = \"box\", size = [3, 0.2, 1], offset = [0, 3.2, 0] }\n";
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
fn a_foot_that_carries_nothing_any_more_can_be_knocked_over() {
    let mut y = Yard::new("bridge_foot", BRIDGE);
    y.run(0.1);
    y.eval("world:find('bridge'):smash(v3(2.5, 0.25, 0.3), v3(0, 0, -10), 0.4)");
    y.run(0.1);
    assert_eq!(y.num("world:find('bridge').standing"), 1.0);
    y.eval("world:find('bridge'):smash(v3(2.5, 0.25, 0.3), v3(0, 0, -6000), 0.4)");
    y.run(0.05);
    let left = y.num("world:find('bridge').standing");
    assert!((0.6..1.0).contains(&left), "{left} stands, the foot of a pier has to give way and nothing else yet");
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
fn somebody_heavy_runs_through_a_wall_and_others_do_not() {
    let wall = "[[entity]]\nname = \"wall\"\nmodel = \"wall\"\npos = [0, 0, -3]\n\
                collider = { shape = \"box\", size = [2, 1, 0.15], offset = [0, 1, 0] }\n";
    for (who, breaks) in [("man", 1.0), ("ram", 0.0)] {
        let held = format!("[[entity]]\nname = \"held\"\ncharacter = \"{who}\"\n{wall}");
        let mut y = Yard::new(&format!("run_{who}"), &held);
        y.eval("held.vel = v3(0, 0, -6)");
        y.run(1.5);
        let whole = y.num("world:find('wall').broken and 0 or 1");
        assert_eq!(whole, breaks, "{who} ran into the wall");
    }
}
#[test]
fn an_attack_breaks_what_it_meets_only_with_smash() {
    let jar = "[[entity]]\nname = \"jar\"\nmodel = \"jar\"\npos = [0.65, 0.8, -2]\n\
               collider = { shape = \"box\", size = [0.15, 0.2, 0.15], offset = [0, 0.2, 0] }\n";
    for (who, whole) in [("man", 1.0), ("fist", 0.0)] {
        let held = format!("[[entity]]\nname = \"held\"\ncharacter = \"{who}\"\n{jar}");
        let mut y = Yard::new(&format!("blow_{who}"), &held);
        y.eval("held:attack{ bone = 'hand_r', radius = 0.4 } held.vel = v3(0, 0, -3)");
        y.run(1.2);
        assert_eq!(y.num("world:find('jar').broken and 0 or 1"), whole, "{who}");
    }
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
#[test]
fn somebody_heavy_who_is_held_up_throws_himself_against_it() {
    let wall = "[[entity]]\nname = \"wall\"\nmodel = \"wall\"\npos = [0, 0, -0.5]\n\
                collider = { shape = \"box\", size = [2, 1, 0.15], offset = [0, 1, 0] }\n";
    for (who, breaks) in [("man", 1.0), ("ram", 0.0)] {
        let held = format!("[[entity]]\nname = \"held\"\ncharacter = \"{who}\"\n{wall}");
        let mut y = Yard::new(&format!("held_{who}"), &held);
        y.eval("held.vel = v3(0, 0, -0.5)");
        y.run(2.0);
        assert_eq!(y.num("world:find('wall').broken and 0 or 1"), 1.0, "{who} only leaned against the wall");
        y.eval("held.vel = v3(0, 0, -6)");
        y.run(2.0);
        assert_eq!(y.num("world:find('wall').broken and 0 or 1"), breaks, "{who} stood at the wall");
    }
}
#[test]
fn somebody_heavy_who_is_wedged_between_two_walls_gets_through() {
    let wall = |name: &str, x: f32, yaw: f32| {
        format!(
            "[[entity]]\nname = \"{name}\"\nmodel = \"wall\"\npos = [{x}, 0, -1.2]\nrot = [{yaw}, 0, 0]\n\
             collider = {{ shape = \"box\", size = [2, 1, 0.15], offset = [0, 1, 0] }}\n"
        )
    };
    let held = "[[entity]]\nname = \"held\"\ncharacter = \"ram\"\n";
    let mut y = Yard::new("wedged", &[held, &wall("left", -1.2, 45.0), &wall("right", 1.2, -45.0)].concat());
    y.eval("held.vel = v3(0, 0, -0.5)");
    y.run(5.0);
    let broken = "(world:find('left').broken or world:find('right').broken) and 1 or 0";
    assert_eq!(y.num(broken), 0.0);
    let z = y.num("held.pos.z");
    assert!((-2.2..-1.3).contains(&z), "not between the walls: {z}");
    y.eval("held.vel = v3(0, 0, -6)");
    y.run(3.0);
    assert_eq!(y.num(broken), 1.0, "still wedged at {}", y.num("held.pos.z"));
}

#[test]
fn trace_rubble() {
    let mut y = Yard::new("bridge_trace", BRIDGE);
    y.run(0.1);
    y.eval(PIER);
    for k in 1..=40 {
        y.run(0.5);
        println!("T {}\n{}", k as f32 * 0.5, y.g.world.borrow().trace());
    }
}
#[test]
fn trace_saved() {
    let mut y = Yard::new("bridge_traced", BRIDGE);
    y.run(0.1);
    y.eval(PIER);
    y.run(8.0);
    println!("S before\n{}", y.g.world.borrow().trace());
    y.reload();
    println!("S loaded\n{}", y.g.world.borrow().trace());
    for k in 1..=6 {
        y.run(0.1);
        println!("S {k}\n{}", y.g.world.borrow().trace());
    }
}
