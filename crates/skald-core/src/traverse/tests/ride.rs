//! An etwas, das fährt.
use super::Probe;

#[test]
fn what_moves_carries_those_who_hang_on_it() {
    let find = "for _, e in world:all() do if e.pos.y > 1.4 then tower = e end end";
    let mut p = Probe::new("fahrt", &[([0.0, 1.45, 5.0], [1.2, 1.45, 1.2])], find);
    p.run(0.55, "y = 1,", "");
    p.until(1.4, "", "jump = true,", "hang");
    let from = p.run(0.6, "", "");
    let drive = "tower.pos += v3(0.04, 0, 0)";
    let mut at = from;
    for _ in 0..60 {
        p.l.eval(drive);
        at = p.run(1.0 / 60.0, "", "");
    }
    assert!((at.x - from.x - 2.4).abs() < 0.05 && (at.y - from.y).abs() < 0.03, "{from} {at} {:?}", p.seen);
    p.clean();
    // Wer loslässt, behält den Schwung
    p.l.eval(drive);
    p.run(1.0 / 60.0, "", "drop = true,");
    let far = p.run(0.3, "", "");
    p.saw("foot");
    assert!(far.x - at.x > 0.4, "{at} {far}");
}
