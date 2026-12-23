//! Rückstoß und Streuung einer Waffe, Schritt für Schritt.
use super::hilfe::Yard;

/// 600 Schuss je Minute, kein Zufall, nichts kehrt zurück
const GUN: &str = "arms = require('skald/arms')\n\
    arms.define('t', { rate = 600, equip = 0,\n\
        spread = { hip = 2, aim = 1, move = 0, run = 3, air = 5, land = 2, shot = 0, settle = 6 },\n\
        recoil = { pattern = { { 0, 1 }, { 1, 0 }, { -1, 0 } }, again = 2, random = 0, rise = 0.05, back = 0 } })\n\
    a = arms.hold({ 't' }, 1)\n\
    function step(fire, body)\n\
        body = body or { speed = 0, grounded = true }\n\
        return arms.step(a, { fire = fire, yaw = 0, pitch = 0 }, 1 / 60, body)\n\
    end";

#[test]
fn a_long_burst_repeats_the_end_of_its_pattern() {
    let mut y = Yard::new("recoil", "");
    y.eval(GUN);
    // Der erste Stoß steigt über drei Bilder, nicht in einem
    y.eval("step(true) step(true)");
    let up = y.num("a.ry");
    assert!((0.2..0.5).contains(&up), "{up}");
    y.eval(
        "arms.fill(a)\n\
         way = {}\n\
         while #way < 6 do\n\
             for _, ev in step(true) do\n\
                 table.insert(way, string.format('%.0f/%.0f', math.abs(a.rx), a.ry))\n\
             end\n\
         end",
    );
    assert_eq!(y.eval("return table.concat(way, ' ')"), "0/0 0/1 1/1 0/1 1/1 0/1");
}
#[test]
fn running_and_landing_make_a_shot_unsteady_for_a_moment() {
    let mut y = Yard::new("unsteady", "");
    y.eval(GUN);
    let near = |a: f32, b: f32| assert!((a - b).abs() < 0.12, "{a} instead of {b}");
    y.eval("step(false)");
    near(y.num("arms.spread(a)"), 2.0);
    y.eval("step(false, { speed = 5, grounded = true, runs = true })");
    near(y.num("arms.spread(a)"), 5.0);
    y.eval("for _ = 1, 15 do step(false) end");
    near(y.num("arms.spread(a)"), 3.5);
    y.eval("for _ = 1, 30 do step(false) end");
    y.eval("for _ = 1, 18 do step(false, { speed = 0, grounded = false }) end");
    near(y.num("arms.spread(a)"), 7.0);
    y.eval("step(false)");
    near(y.num("arms.spread(a)"), 3.0);
    // Ein kleiner Hüpfer zählt nicht
    y.eval("for _ = 1, 30 do step(false) end");
    y.eval("for _ = 1, 6 do step(false, { speed = 0, grounded = false }) end step(false)");
    near(y.num("arms.spread(a)"), 2.0);
}
