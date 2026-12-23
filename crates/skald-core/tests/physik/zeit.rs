//! Was Tausende Körper kosten: Rechnen, Schlafen, Merken und Zurückholen. Nur Zahlen, nichts wird geprüft.
//! `cargo test --release -p skald-core --test physik -- --ignored --nocapture --test-threads 1 time_of`
use super::hilfe::Yard;
use std::{
    alloc::{GlobalAlloc, Layout, System},
    sync::atomic::{AtomicUsize, Ordering::Relaxed},
    time::Instant,
};

/// Zählt mit, wie viel Speicher gerade belegt ist
struct Count;
static HELD: AtomicUsize = AtomicUsize::new(0);
#[global_allocator]
static ALL: Count = Count;
unsafe impl GlobalAlloc for Count {
    unsafe fn alloc(&self, l: Layout) -> *mut u8 {
        HELD.fetch_add(l.size(), Relaxed);
        unsafe { System.alloc(l) }
    }
    unsafe fn dealloc(&self, p: *mut u8, l: Layout) {
        HELD.fetch_sub(l.size(), Relaxed);
        unsafe { System.dealloc(p, l) }
    }
}

/// Zehn Lagen Kisten fallen übereinander, je mehr, desto breiter
fn field(n: usize, threads: usize) -> Yard {
    let mut y = Yard::new(&format!("field{n}_{threads}"), "");
    y.g.world.borrow_mut().phys.threads = threads;
    let side = (n as f32 / 10.0).sqrt().ceil();
    y.eval(&format!(
        "local s = {side}; for i = 0, {n} - 1 do world:spawn({{ pos = v3((i % s - s / 2) * 0.62 + (i % 7) * 0.02, \
         0.4 + i // (s * s) * 0.7, (i // s % s - s / 2) * 0.62 + (i % 3) * 0.03), mass = 12, tags = {{ 'box' }}, \
         collider = {{ shape = 'box', size = {{ 0.2 + (i % 4) * 0.02, 0.2, 0.25 }}, material = 'wood' }} }}) end"
    ));
    y
}
fn ms(t: Instant) -> f32 {
    t.elapsed().as_secs_f32() * 1e3
}
/// Mittel, Median und das längste Bild
fn told(mut all: Vec<f32>) -> String {
    let mean = all.iter().sum::<f32>() / all.len() as f32;
    all.sort_by(f32::total_cmp);
    format!("mean {mean:6.2} median {:6.2} worst {:6.2}", all[all.len() / 2], all[all.len() - 1])
}
fn frames(y: &mut Yard, n: usize) -> Vec<f32> {
    let frame = |y: &mut Yard| {
        let t = Instant::now();
        y.run(1.0 / 60.0);
        ms(t)
    };
    (0..n).map(|_| frame(y)).collect()
}
fn awake(y: &Yard) -> usize {
    y.g.world.borrow().phys.w.islands.active_bodies().count()
}
/// Mehrmals dasselbe messen und das schnellste nehmen: So stört nicht, was der Rechner sonst noch tut
fn best(n: usize, mut f: impl FnMut()) -> f32 {
    let once = |f: &mut dyn FnMut()| {
        let t = Instant::now();
        f();
        ms(t)
    };
    (0..n).map(|_| once(&mut f)).fold(f32::MAX, f32::min)
}
fn snapshots(y: &mut Yard) -> String {
    let was = HELD.load(Relaxed);
    let first = y.g.world.borrow().keep();
    let size = (HELD.load(Relaxed) - was) as f32 / 1e6;
    let was = HELD.load(Relaxed);
    let body = y.g.world.borrow().phys.keep();
    let bodies = (HELD.load(Relaxed) - was) as f32 / 1e6;
    let mut all = vec![];
    let only = best(12, || all.push(y.g.world.borrow().phys.keep()));
    let drops = best(12, || drop(all.pop()));
    let mut all = vec![];
    let keep = best(12, || all.push(y.g.world.borrow().keep()));
    let back = best(12, || y.g.world.borrow_mut().go_back(&first));
    drop(body);
    format!(
        "{size:.1} MB ({bodies:.1} physics), keep {keep:.2} ms ({only:.2} physics, {drops:.2} to drop it), go back \
         {back:.2} ms"
    )
}
/// Dasselbe mehrmals gerechnet. Je Bild zählt die schnellste Runde, dazu steht die Runde, wie sie ein Spieler erlebt
#[test]
#[ignore]
fn time_of_thousands_of_bodies() {
    for n in [1000, 2000, 5000] {
        for t in [1, 2, 3, 4, 6, 0] {
            let (mut low, mut felt) = (vec![f32::MAX; 180], vec![]);
            let mut last = None;
            for _ in 0..4 {
                let mut y = field(n, t);
                let all = frames(&mut y, 180);
                low.iter_mut().zip(&all).for_each(|(a, b)| *a = a.min(*b));
                felt.extend(all);
                last = Some(y);
            }
            let rest = low.split_off(60);
            eprintln!("{n} bodies, {t} threads: falling {}", told(low));
            eprintln!("    settling {}, as felt {}, {} awake", told(rest), told(felt), awake(last.as_ref().unwrap()));
        }
    }
}
#[test]
#[ignore]
fn time_of_a_snapshot() {
    for n in [100, 1000, 5000] {
        let mut y = field(n, 1);
        y.g.world.borrow_mut().begin_round();
        y.run(0.8);
        eprintln!("{n} bodies, {} awake: {}", awake(&y), snapshots(&mut y));
        y.run(5.0);
        eprintln!("{n} bodies, {} awake: {}", awake(&y), snapshots(&mut y));
        let rest = (0..4).map(|_| frames(&mut y, 60)).reduce(|a, b| a.iter().zip(b).map(|(a, b)| a.min(b)).collect());
        eprintln!("    a frame while all sleep: {}", told(rest.unwrap()));
    }
}
/// Wie es sich anfühlt, wenn andere Programme einen Teil der Kerne auslasten. Viele kurze Runden abwechselnd, damit
/// alle dasselbe Wetter haben
#[test]
#[ignore]
fn time_of_a_busy_machine() {
    let cores = std::thread::available_parallelism().unwrap().get();
    for busy in [0, cores / 2, cores - 2, cores] {
        let done = std::sync::atomic::AtomicBool::new(false);
        std::thread::scope(|s| {
            for _ in 0..busy {
                s.spawn(|| while !done.load(Relaxed) {});
            }
            let kinds = [1, 3, 0];
            let mut all = [vec![], vec![], vec![]];
            for _ in 0..9 {
                for (k, t) in kinds.iter().enumerate() {
                    let mut y = field(2000, *t);
                    let ms = frames(&mut y, 70);
                    all[k].push(ms.iter().sum::<f32>() / ms.len() as f32);
                }
            }
            for (t, mut a) in kinds.iter().zip(all) {
                a.sort_by(f32::total_cmp);
                eprintln!("2000 bodies, {busy} of {cores} cores busy, {t} threads: ms per frame, by round {a:.1?}");
            }
            done.store(true, Relaxed);
        });
    }
}
/// Mauern stehen in Reihen, dann geht zwischen ihnen etwas hoch
#[test]
#[ignore]
fn time_of_a_collapse() {
    for n in [1, 4, 12, 30] {
        let wall = |k: usize| {
            format!(
                "[[entity]]\nname = \"w{k}\"\nmodel = \"wall\"\npos = [{}, 0, {}]\n\
                 collider = {{ shape = \"box\", size = [2, 1, 0.15], offset = [0, 1, 0] }}\n",
                (k % 5) as f32 * 4.6 - 9.2,
                (k / 5) as f32 * 2.0 - 5.0
            )
        };
        let scene: String = (0..n).map(wall).collect();
        let (mut low, mut felt) = (vec![f32::MAX; 240], vec![]);
        let mut said = String::new();
        for round in 0..3 {
            let mut y = Yard::new(&format!("collapse{n}_{round}"), &scene);
            y.run(0.2);
            y.eval("for k = 0, 40 do local w = world:find('w' .. k); if w then w:crumble() end end");
            let all = frames(&mut y, 240);
            low.iter_mut().zip(&all).for_each(|(a, b)| *a = a.min(*b));
            felt.extend(all);
            let chips: usize = y.g.world.borrow().wrecks.list.values().map(|w| w.places().len()).sum();
            said = format!("{n} walls, {chips} stones, {} awake at the end", awake(&y));
        }
        let first = low[0];
        eprintln!("{said}: first frame {first:.2} ms, best of three {}, as felt {}", told(low), told(felt));
    }
}
