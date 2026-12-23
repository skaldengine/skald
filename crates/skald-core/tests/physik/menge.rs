//! Viele Körper: gleiches Ergebnis auf jeder Zahl von Kernen, Schlaf
use super::hilfe::Yard;

/// Ein Berg aus `n` Kisten fällt auf einen Haufen
fn heap(n: usize, threads: usize) -> Yard {
    let mut y = Yard::new(&format!("heap{n}_{threads}"), "");
    y.g.world.borrow_mut().phys.threads = threads;
    y.eval(&format!(
        "for i = 0, {n} - 1 do world:spawn({{ pos = v3((i % 10) * 0.62 - 3 + (i % 7) * 0.02, 0.4 + (i // 100) * 0.7, \
         (i // 10 % 10) * 0.62 - 3 + (i % 3) * 0.03), mass = 12, tags = {{ 'box' }}, \
         collider = {{ shape = 'box', size = {{ 0.2 + (i % 4) * 0.02, 0.2, 0.25 }}, material = 'wood' }} }}) end"
    ));
    y
}
/// Wie viele Kisten noch wach sind
const AWAKE: &str =
    "(function() local n = 0; for _, b in world:all('box') do n += b.asleep and 0 or 1 end return n end)()";
const SUM: &str = "local s = v3(); for _, b in world:all('box') do s += b.pos * (1 + b.id % 13) end; \
                   return string.format('%.6f %.6f %.6f', s.x, s.y, s.z)";

#[test]
fn threads_do_not_change_the_result() {
    let of = |t| {
        let mut y = heap(300, t);
        y.run(2.0);
        y.eval(SUM)
    };
    let one = of(1);
    assert_eq!(one, of(2));
    assert_eq!(one, of(4));
    // Auch nicht, wenn sie mittendrin wechselt, wie es die Physik auf einem beschäftigten Rechner tut
    let mut y = heap(300, 9);
    for k in 0..12 {
        y.g.world.borrow_mut().phys.threads = [3, 1, 2][k % 3];
        y.run(1.0 / 6.0);
    }
    assert_eq!(one, y.eval(SUM));
}
#[test]
fn a_heap_falls_asleep() {
    let mut y = heap(100, 0);
    y.run(9.0);
    let awake = y.num(AWAKE);
    assert!(awake < 6.0, "{awake} boxes are still awake");
}
