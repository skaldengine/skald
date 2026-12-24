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
fn a_lamp_falls_when_its_beam_is_taken_away() {
    let crane = "[[entity]]\nname = \"beam\"\npos = [0, 4, 0]\ncollider = { shape = \"box\", size = [0.5, 0.1, 0.1] }\n\
                 [[entity]]\nname = \"lamp\"\npos = [0, 2, 0]\nmass = 5\ncollider = { shape = \"box\", \
                 size = [0.1, 0.1, 0.1] }\n[[joint]]\nname = \"line\"\nkind = \"rope\"\na = \"lamp\"\nb = \"beam\"\n\
                 to = [0, 0, 0]\n";
    let mut y = Yard::new("beam", crane);
    y.run(1.0);
    let h = y.num("world:find('lamp').pos.y");
    assert!((h - 2.0).abs() < 0.1, "the lamp hangs at {h}");
    y.eval("world:find('beam'):remove()");
    y.run(2.0);
    let h = y.num("world:find('lamp').pos.y");
    assert!(h < 0.3, "the lamp still hangs at {h}, but nothing holds it");
    assert_eq!(y.eval("return world:joint('line') == nil"), "true");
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
#[test]
fn a_boat_takes_its_deck_and_its_passenger_along() {
    let sea = "[[water]]\npos = [0, 1.5, 0]\nsize = [80, 80]\n[[entity]]\nname = \"held\"\ncharacter = \"mensch\"\n\
               pos = [0, 1.7, 0]\n[[entity]]\nname = \"boat\"\npos = [0, 1.5, 0]\nboat = { size = [6, 3, 0.8], \
               mass = 1200, bow = 6 }\ncollider = { shape = \"box\", size = [1.2, 0.03, 2.4], offset = [0, -0.2, 0] }\n";
    let mut y = Yard::new("boat", sea);
    y.run(1.0);
    y.eval("world:find('boat'):sail(1, 0)");
    y.run(4.0);
    let far = "vector.magnitude((held.pos - world:find('boat').pos) * v3(1, 0, 1))";
    let (z, away) = (y.num("world:find('boat').pos.z"), y.num(far));
    assert!(z < -2.0, "the boat only gets to z = {z}");
    assert!(away < 1.0, "the passenger is {away} m from the middle of the boat");
    // Umgesetzt bleibt es dort, auch nach dem Laden
    y.eval("world:find('boat'):sail(0, 0) world:find('boat').pos = v3(12, 1.5, 0)");
    y.run(0.5);
    let x = y.num("world:find('boat').pos.x");
    assert!((x - 12.0).abs() < 1.0, "the boat went back to x = {x}");
    y.reload();
    y.run(0.5);
    let x = y.num("world:find('boat').pos.x");
    assert!((x - 12.0).abs() < 1.0, "after loading the boat is at x = {x}");
    // Ohne Deck schwimmt und fährt es weiter
    y.eval("world:find('boat'):collider(false) world:find('boat'):sail(1, 0)");
    y.run(4.0);
    let (z, h) = (y.num("world:find('boat').pos.z"), y.num("world:find('boat').pos.y"));
    assert!(z < -2.0 && (h - 1.5).abs() < 0.8, "without its deck the boat is at z = {z}, y = {h}");
}
#[test]
fn a_lamp_on_a_moved_beam_keeps_its_rope_after_loading() {
    let crane = "[[entity]]\nname = \"beam\"\npos = [0, 6, 0]\ncollider = { shape = \"box\", size = [0.5, 0.1, 0.1] }\n\
                 [[entity]]\nname = \"lamp\"\npos = [0, 4, 0]\nmass = 5\ncollider = { shape = \"box\", \
                 size = [0.1, 0.1, 0.1] }\n[[joint]]\nname = \"line\"\nkind = \"rope\"\na = \"lamp\"\nb = \"beam\"\n\
                 to = [0, 0, 0]\nstrength = 1500\n";
    let mut y = Yard::new("crane", crane);
    for _ in 0..90 {
        y.eval("local b = world:find('beam') b.pos = b.pos + v3(0.02, 0, 0)");
        y.run(1.0 / 60.0);
    }
    y.run(2.0);
    y.reload();
    y.run(1.0);
    let away = y.num("vector.magnitude(world:find('lamp').pos - world:find('beam').pos)");
    assert!(away < 2.1, "the lamp is {away} m from the beam, its rope tore");
}
#[test]
fn a_sword_that_was_dropped_lies_there_after_loading() {
    let mut y = Yard::new("sword", "[[entity]]\nname = \"sword\"\npos = [0, 1.5, 0]\n");
    y.eval("world:find('sword'):loosen({ shape = 'box', size = { 0.05, 0.05, 0.5 } }, 2)");
    y.run(1.5);
    y.eval("world:find('sword'):nature{ drag = 0.3 }");
    y.reload();
    y.run(0.5);
    let (h, kg) = (y.num("world:find('sword').pos.y"), y.num("world:find('sword').mass"));
    assert!(h.abs() < 0.2 && (kg - 2.0).abs() < 0.01, "the sword is at {h} and weighs {kg} kg");
    y.eval("world:find('sword'):kick(v3(0, 8, 0))");
    y.run(0.2);
    assert!(y.num("world:find('sword').pos.y") > h + 0.1, "it is no longer loose");
}
#[test]
fn what_a_spawned_thing_carries_hangs_on_it_after_loading() {
    let mut y = Yard::new("cart", "[[entity]]\nname = \"box\"\npos = [3, 1, 0]\n");
    y.eval("local c = world:spawn{ name = 'cart', save = true, pos = v3(0, 0, 0) }");
    y.eval("world:find('box'):attach(world:find('cart'), nil, v3(0, 1, 0))");
    y.run(0.1);
    y.reload();
    y.eval("world:find('cart').pos = v3(5, 0, 0)");
    y.run(0.1);
    let away = y.num("vector.magnitude(world:find('box').pos - v3(5, 1, 0))");
    assert!(away < 0.05, "the box is {away} m from its place on the cart");
}
#[test]
fn a_cut_rope_is_still_cut_after_loading() {
    let lamp = "[[entity]]\nname = \"lamp\"\npos = [0, 3, 0]\nmass = 5\ncollider = { shape = \"box\", \
                size = [0.1, 0.1, 0.1] }\n[[rope]]\nname = \"line\"\na = \"lamp\"\nfrom = [0, 0.1, 0]\n\
                to = [0, 5, 0]\nlink = 0.2\nmass = 0.2\n[[joint]]\nname = \"winch\"\nkind = \"rope\"\na = \"lamp\"\n\
                to = [0, 5, 0]\nlength = 9\n";
    let mut y = Yard::new("line", lamp);
    y.run(0.5);
    assert!(y.num("world:find('lamp').pos.y") > 2.5, "the rope does not hold the lamp");
    y.eval("world:slash(v3(-1, 4, 0), v3(1, 4, 0)) world:joint('winch').length = 7");
    y.run(2.0);
    let far = "(function() local n = 0 for _, l in world:all('line') do n = math.max(n, l.pos.y) end return n end)()";
    let (h, top) = (y.num("world:find('lamp').pos.y"), y.num(far));
    assert!(h < 0.5, "the lamp still hangs at {h}");
    y.reload();
    y.run(1.0);
    let (h2, top2, long) = (y.num("world:find('lamp').pos.y"), y.num(far), y.num("world:joint('winch').length"));
    assert!(h2 < 0.5 && (long - 7.0).abs() < 1e-3, "after loading the lamp is at {h2}, the winch {long} m long");
    assert!((top - top2).abs() < 0.5, "the upper end was at {top}, now it is at {top2}");
}
