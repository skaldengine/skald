//! `skald/shooter/ride`: einsteigen, fahren, zerstört werden, wiederkommen.
use super::hilfe::Yard;

const SCENE: &str = "[[entity]]\nname = \"held\"\ncharacter = \"mensch\"\npos = [-1.9, 0, 20]\n\
                     [[entity]]\nname = \"buggy\"\ncar = \"gt\"\npos = [0, 0.05, 20]\n";

fn seated(name: &str) -> Yard {
    let mut y = Yard::new(name, SCENE);
    y.eval(
        "shooter, ride = require('skald/shooter'), require('skald/shooter/ride')\n\
         shooter.quiet = true\n\
         r = ride.new(world:find('buggy'), { hp = 200, back = 2, seat = {\n\
             { drives = true, at = { -0.4, 0.45, 0 } }, { at = { 0.4, 0.45, 0 }, out = { 1.6, 0, 0 } },\n\
         } })\n\
         s = shooter.new(held, { team = 'red' })\n\
         go(function() while true do wait(0.001) shooter.update(1 / 60) end end)\n\
         s.command = { x = 0, y = 0, use = true }",
    );
    y.run(1.2);
    y
}

#[test]
fn a_shooter_drives_away() {
    let mut y = seated("ride_drive");
    assert_eq!(y.eval("return s.ride == r and s.place == 1 and held.seated == 1"), "true");
    y.eval("s.command = { x = 0, y = 1 }");
    y.run(2.0);
    assert!(y.num("r.car.speed") > 2.0, "{} m/s", y.num("r.car.speed"));
    assert!(y.num("dist(held.pos, r.e.pos)") < 1.5);
    assert_eq!(y.eval("return ride.armed(s)"), "false");
    // Wer aussteigt, steht daneben und geht wieder selbst
    y.eval("s.command = { x = 0, y = 0, use = true }");
    y.run(1.2);
    assert_eq!(y.eval("return s.ride == nil and held.mounted == nil and next(r.seats) == nil"), "true");
}

#[test]
fn a_wreck_takes_everybody_with_it_and_comes_back() {
    let mut y = seated("ride_wreck");
    y.eval("s.command = { x = 0, y = 1 }");
    y.run(1.5);
    y.eval("ride.hurt(r, 150)");
    y.run(0.1);
    assert_eq!(y.eval("return s:dead() or r.wreck > 0"), "false");
    y.eval("ride.hurt(r, 150)");
    y.run(0.1);
    assert_eq!(y.eval("return s:dead() and s.ride == nil and r.wreck > 0"), "true");
    y.run(2.5);
    assert_eq!(y.eval("return r.wreck == 0 and r.hp == 200 and dist(r.e.pos, r.home.pos) < 0.5"), "true");
}
