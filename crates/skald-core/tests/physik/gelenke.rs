//! Gelenke, Seile, Wagen und Lasten im fertigen Spiel
use super::hilfe::Yard;

const WALL: &str = "[[entity]]\nname = \"wall\"\nmodel = \"wall\"\ncollider = { shape = \"box\", \
                    size = [2, 1, 0.15], offset = [0, 1, 0] }\n";

#[test]
fn a_cart_stands_on_its_springs_and_drives_forward() {
    let cart = "[[entity]]\nname = \"cart\"\npos = [0, 0.4, 0]\nmass = 200\ncollider = { shape = \"box\", \
                size = [0.5, 0.2, 0.9], offset = [0, 0.3, 0] }\n[[vehicle]]\nname = \"cart\"\nbody = \"cart\"\n\
                power = 900\nwheel = [{ at = [-0.6, 0.1, -0.7], radius = 0.35 }, { at = [0.6, 0.1, -0.7], \
                radius = 0.35 }, { at = [-0.6, 0.1, 0.7], radius = 0.35 }, { at = [0.6, 0.1, 0.7], radius = 0.35 }]\n";
    let mut y = Yard::new("cart", cart);
    y.run(2.0);
    let h = y.num("world:find('cart').pos.y");
    assert!((0.22..0.28).contains(&h), "the cart hangs at {h}");
    let v = y.eval("return tostring(world:find('cart').speed)");
    assert!(y.num("vector.magnitude(world:find('cart').speed)") < 0.05, "it does not come to rest: {v}");
    y.eval("world:vehicle('cart').drive = 1");
    y.run(2.0);
    let z = y.num("world:find('cart').pos.z");
    assert!(z < -2.0, "after two seconds of driving it is at z = {z}");
    y.eval("local c = world:vehicle('cart'); c.drive = 0; c.brake = 0.25");
    y.run(2.0);
    assert!(y.num("vector.magnitude(world:find('cart').speed)") < 0.1, "it does not brake");
}
#[test]
fn a_cut_rope_drops_its_load() {
    let lamp = "[[entity]]\nname = \"lamp\"\npos = [0, 2, 0]\nmass = 4\ncollider = { shape = \"sphere\", \
                size = [0.12] }\n[[rope]]\nname = \"line\"\na = \"lamp\"\nfrom = [0, 0.12, 0]\nto = [0, 4, 0]\n";
    let mut y = Yard::new("cut", lamp);
    y.run(1.5);
    let h = y.num("world:find('lamp').pos.y");
    assert!((1.7..2.2).contains(&h), "the lamp hangs at {h}");
    let n = y.num("(world:slash(v3(-1, 3, 0), v3(1, 3, 0), 0.02))");
    assert!((1.0..3.0).contains(&n), "{n} joints are cut");
    y.run(2.0);
    let h = y.num("world:find('lamp').pos.y");
    assert!(h < 0.5, "the lamp is still at {h}");
    assert_eq!(y.num("(world:slash(v3(-1, 9, 0), v3(1, 9, 0)))"), 0.0);
}
#[test]
fn what_hangs_on_a_wall_falls_with_it() {
    let lamp = format!(
        "{WALL}[[entity]]\nname = \"lamp\"\npos = [0, 1.2, 0.6]\nmass = 4\ncollider = {{ shape = \"sphere\", \
         size = [0.12] }}\n[[joint]]\nname = \"hook\"\nkind = \"rope\"\na = \"lamp\"\nb = \"wall\"\nto = [0, 1.8, 0.2]\n\
         length = 0.7\n"
    );
    let mut y = Yard::new("hook", &lamp);
    y.run(1.5);
    let h = y.num("world:find('lamp').pos.y");
    assert!((0.9..1.5).contains(&h), "the lamp hangs at {h}");
    y.eval("world:find('wall'):crumble()");
    y.run(3.0);
    let h = y.num("world:find('lamp').pos.y");
    let left = y.num("world:find('wall').standing");
    assert!(h < 0.9, "{left} of the wall stands, the lamp is still at {h}");
}
#[test]
fn a_gate_that_swung_open_still_hangs_after_loading() {
    let gate = "[[entity]]\nname = \"gate\"\npos = [0, 1, 0]\nmass = 20\ncollider = { shape = \"box\", \
                size = [0.5, 0.5, 0.05] }\n[[joint]]\nname = \"hinge\"\nkind = \"hinge\"\na = \"gate\"\n\
                at = [-0.5, 0, 0]\naxis = [0, 1, 0]\nfriction = 40\n";
    let mut y = Yard::new("gate", gate);
    y.run(0.2);
    y.eval("world:find('gate').speed = v3(0, 0, 3)");
    y.run(1.0);
    let z = y.num("world:find('gate').pos.z");
    assert!(z.abs() > 0.1, "it does not swing");
    y.reload();
    y.run(2.0);
    // Die Mitte bleibt einen halben Meter von der Angel
    let (away, h) =
        (y.num("vector.magnitude(world:find('gate').pos - v3(-0.5, 1, 0))"), y.num("world:find('gate').pos.y"));
    assert!((away - 0.5).abs() < 0.05 && (h - 1.0).abs() < 0.05, "the gate is {away} m from its hinge at {h}");
}
