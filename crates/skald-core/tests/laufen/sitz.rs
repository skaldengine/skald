//! In etwas sitzen, das fährt: einsteigen, mitfahren, Platz besetzt, aussteigen.
use super::{
    hilfe::{Lauf, Quader, quader},
    near,
};

/// `name`: Jede Prüfung braucht ihren eigenen Ordner, sie laufen gleichzeitig
fn cart(name: &str) -> Lauf {
    let b = Quader { name: "cart".into(), ..quader([0.0, 0.2, -3.0], [0.5, 0.2, 0.5]) };
    let mut l = Lauf::new(name, [-1.6, 0.0, -3.0], &[b]);
    l.walk(0.0, 0.0, 0.2);
    l.eval("cart = world:find('cart'); seat = { at = v3(0, 0.45, 0), legs = { 0.5, 0.3 }, seconds = 0.4 }");
    l
}

#[test]
fn whoever_sits_goes_along() {
    let mut l = cart("sitz_mit");
    l.eval("held:sit(cart, seat)");
    let half = l.walk(0.0, 0.0, 0.2);
    assert!(l.eval("return held.seated > 0.2 and held.seated < 0.9") == "true", "{half:?}");
    let b = l.walk(0.0, 0.0, 0.5);
    assert!(l.eval("return held.seated == 1 and held.mounted.name == 'cart'") == "true", "{b:?}");
    assert!(near(b.pos.y, 0.35) && near(b.pos.x, 0.0) && b.hips > 0.6 && b.hips < 0.95, "{b:?}");
    // Der Wagen fährt und dreht sich, der Sitz mit ihm
    l.eval("cart.pos = v3(5, 0.2, -3); cart.yaw = 90");
    let b = l.walk(0.0, 0.0, 0.1);
    assert!(near(b.pos.x, 5.0) && (b.yaw - 90.0).abs() < 0.5, "{b:?}");
    // Eine Waffe im Anschlag ändert nichts am Sitz
    l.eval("held:sit_aim(v3(1, 0.2, 0))");
    let b = l.walk(0.0, 0.0, 0.1);
    assert!(near(b.pos.x, 5.0) && b.hips.is_finite(), "{b:?}");
}

#[test]
fn getting_out_ends_beside_it() {
    let mut l = cart("sitz_aus");
    l.eval("seat.seconds = 0; seat.out = v3(-1.4, 0, 0.2); held:sit(cart, seat)");
    l.walk(0.0, 0.0, 0.1);
    l.eval("held:dismount(0.3, 'right')");
    let b = l.walk(0.0, 0.0, 0.6);
    assert!(l.eval("return held.mounted == nil") == "true", "{b:?}");
    assert!(near(b.pos.x, 1.4) && near(b.pos.y, 0.0) && near(b.pos.z, -2.8) && b.grounded, "{b:?}");
}

#[test]
fn a_seat_holds_one() {
    let mut l = cart("sitz_voll");
    l.eval("seat.seconds = 0; held:sit(cart, seat)");
    l.eval("other = world:spawn({ character = 'mensch', pos = v3(3, 0, 0) })");
    let taken = l.eval("local ok, e = pcall(function() other:sit(cart, seat) end); return tostring(e)");
    assert!(taken.contains("already sits"), "{taken}");
    let free = l.eval("seat.at = v3(0.5, 0.45, 0); return pcall(function() other:sit(cart, seat) end)");
    assert!(free.starts_with("true"), "{free}");
}
