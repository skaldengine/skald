//! Was hält, verschwindet, oder ein Skript setzt sie woandershin.
use super::Probe;

const TOWER: [super::Kasten; 1] = [([0.0, 1.45, 5.0], [1.2, 1.45, 1.2])];

/// Hängt an der Kante des Turms, `tower` ist er
fn hanging(name: &str) -> Probe {
    let find = "for _, e in world:all() do if e.pos.y > 1.4 then tower = e end end";
    let mut p = Probe::new(name, &TOWER, find);
    p.run(0.55, "y = 1,", "");
    p.until(1.4, "", "jump = true,", "hang");
    p.run(0.6, "", "");
    p
}
#[test]
fn nobody_hangs_on_an_edge_that_is_gone() {
    let mut p = hanging("fort");
    p.l.eval("tower:remove()");
    let at = p.until(2.0, "", "", "foot");
    assert!(at.y > 0.3, "lets go in the air: {at}");
    let at = p.run(1.0, "", "");
    assert!(at.y.abs() < 0.03, "{at} {:?}", p.seen);
}
#[test]
fn nobody_climbs_a_wall_that_is_gone() {
    let mark = "for _, e in world:all() do if e.pos.y > 1.9 then e.climb = true; rock = e end end";
    let mut p = Probe::new("wand_fort", &[([0.0, 3.0, 4.0], [3.0, 3.0, 1.0])], mark);
    p.until(3.0, "y = 1,", "", "climb");
    p.run(1.5, "y = 1,", "");
    p.run(0.4, "", "");
    p.l.eval("rock:remove()");
    p.until(2.0, "", "", "foot");
    let at = p.run(1.2, "", "");
    assert!(at.y.abs() < 0.03, "{at} {:?}", p.seen);
}
#[test]
fn whoever_is_sent_elsewhere_stays_there() {
    for (name, send) in [("weg1", "held:teleport(v3(5, 0, 9))"), ("weg2", "held.pos = v3(5, 0, 9)")] {
        let mut p = hanging(name);
        p.l.eval(send);
        let at = p.run(1.0, "", "");
        assert!((at.x - 5.0).abs() < 0.05 && at.y.abs() < 0.03, "{send}: {at} {:?}", p.seen);
        assert_eq!(p.seen.last().map(String::as_str), Some("foot"));
    }
}
#[test]
fn time_stands_still_on_the_wall_too() {
    let mut p = hanging("starr");
    let from = p.run(0.1, "", "");
    p.l.eval("held.frozen = true");
    let at = p.run(1.0, "", "");
    assert!(at.distance(from) < 0.01, "{from} {at}");
    p.l.eval("held.frozen = false");
    let at = p.run(0.5, "", "");
    assert!(at.distance(from) < 0.03, "{from} {at} {:?}", p.seen);
}
