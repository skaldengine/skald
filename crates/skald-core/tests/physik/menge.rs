//! Viele Körper: gleiches Ergebnis auf jeder Zahl von Kernen, Schlaf, Zeit je Bild
use super::hilfe::Yard;
use std::time::Instant;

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
}
#[test]
fn a_heap_falls_asleep() {
    let mut y = heap(100, 0);
    y.run(9.0);
    let awake = y.num(AWAKE);
    assert!(awake < 6.0, "{awake} boxes are still awake");
}
/// `cargo test --release -p skald-core --test physik -- --ignored --nocapture time_of`
#[test]
#[ignore]
fn time_of_a_thousand_bodies() {
    for (n, t) in [(1000, 1), (1000, 2), (1000, 4), (1000, 8), (2000, 4), (2000, 8), (100, 1), (100, 4)] {
        let mut y = heap(n, t);
        let mut all = vec![];
        for _ in 0..90 {
            let t0 = Instant::now();
            y.run(1.0 / 60.0);
            all.push(t0.elapsed().as_secs_f32() * 1e3);
        }
        let awake = y.num(AWAKE);
        let mean = all[10..].iter().sum::<f32>() / 80.0;
        all.sort_by(f32::total_cmp);
        eprintln!(
            "{n} bodies, {t} threads: mean {mean:.2} ms, median {:.2} ms, worst {:.2} ms, {awake} awake",
            all[45], all[89]
        );
    }
}
