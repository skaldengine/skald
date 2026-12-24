//! Eine Simulation, die woanders gerechnet wird: Der Gast sieht dasselbe, auch über eine enge Leitung.
use glam::Vec2;
use skald_sim::{
    Flat, Sim, SimDesc,
    share::{Guest, Heard, Host, Viewer, Wish},
    table::{X, Z},
    town::col::*,
};

fn sim(text: &str, seed: u64) -> Sim {
    Sim::new(SimDesc::read(&[("a.toml".into(), text.into())], &[]).unwrap(), &Flat, seed).unwrap()
}
fn hamlet(seed: u64) -> Sim {
    sim(&std::fs::read_to_string(concat!(env!("CARGO_MANIFEST_DIR"), "/tests/hamlet.toml")).unwrap(), seed)
}
/// `n` Pakete lang rechnet der eine, und der andere sieht zu. Gibt zurück, wie viele Bytes das waren
fn follow(a: &mut Sim, h: &mut Host, b: &mut Sim, g: &mut Guest, n: usize, bytes: usize) -> usize {
    let mut sent = 0;
    for _ in 0..n {
        if !a.clock.paused {
            a.step();
        }
        h.note(&std::mem::take(&mut a.events));
        h.look(a);
        let p = h.pack(a, Viewer { seat: 1, eye: Some(Vec2::ZERO), bytes }).unwrap();
        sent += p.len();
        assert_ne!(g.hear(b, &p).unwrap(), Heard::Lost);
        g.advance(b, a.stage.tick);
    }
    sent
}
fn same(a: &Sim, b: &Sim, table: usize, cols: &[usize]) {
    let (a, b) = (&a.stage.tables[table], &b.stage.tables[table]);
    assert_eq!(a.count(), b.count(), "{}", a.name);
    for c in cols {
        let off = a.each().filter(|r| !b.is_live(*r) || a.u(*c)[*r] != b.u(*c)[*r]).count();
        assert_eq!(off, 0, "{} of {} {} have another {}", off, a.count(), a.name, a.cols[*c].name);
    }
}
#[test]
fn a_guest_sees_the_same_town() {
    let (mut a, mut b) = (hamlet(3), hamlet(8));
    let (mut h, mut g) = (Host::new(&a, 150.0), Guest::default());
    let first = follow(&mut a, &mut h, &mut b, &mut g, 40, 8000);
    let later = follow(&mut a, &mut h, &mut b, &mut g, 400, 8000);
    println!("{first} bytes in the first 40 messages, then {} each", later / 400);
    assert_eq!((a.stage.seed, a.series.names().count()), (b.stage.seed, b.series.names().count()));
    // Angehalten kommt auch das Letzte noch an
    a.clock.paused = true;
    follow(&mut a, &mut h, &mut b, &mut g, 80, 200_000);
    assert_eq!((a.clock.tick, b.clock.paused), (b.clock.tick, true));
    same(&a, &b, HOUSES, &[KIND, SEG, RESIDENTS, STAFF]);
    same(&a, &b, PEOPLE, &[PLACE, EDGE, HOME, JOB, DOING]);
    same(&a, &b, CARTS, &[PLACE, EDGE, OWNER, TASK]);
    let (t, o) = (a.town.as_ref().unwrap(), b.town.as_ref().unwrap());
    assert_eq!((&t.zones, &t.residents, &t.staff, &t.inside), (&o.zones, &o.residents, &o.staff, &o.inside));
    assert_eq!(t.roads.live().count(), o.roads.live().count());
    assert!((t.books.money - o.books.money).abs() < 0.01);
    // Der Server geht: Hier läuft die Stadt weiter
    let people = b.stage.tables[PEOPLE].count();
    g.take_over(&mut b);
    b.clock.paused = false;
    (0..b.clock.per_day() / 2).for_each(|_| b.step());
    assert!(b.stage.tables[PEOPLE].count() * 10 > people * 8);
}
#[test]
fn a_guest_sees_herds_and_grass() {
    let t = "[ground]\narea = [-60, -60, 60, 60]\ncell = 4\n[layer.grass]\nstart = 0.5\n[kind.hare]\nstart = 200\nspeed = 3\n\
             fields = { food = 1 }\n[[rule]]\nfor = \"hare\"\ngo = \"wander()\"\n[[rule]]\nfor = \"hare\"\nevery = 1\n\
             when = \"chance(0.05)\"\nremove = true\n[[rule]]\nfor = \"cells\"\nevery = 1\nset = { grass = \"rand()\" }";
    let (mut a, mut b) = (sim(t, 1), sim(t, 2));
    let (mut h, mut g) = (Host::new(&a, 40.0), Guest::default());
    follow(&mut a, &mut h, &mut b, &mut g, 60, 1500);
    a.clock.paused = true;
    follow(&mut a, &mut h, &mut b, &mut g, 80, 100_000);
    let k = a.table("hare").unwrap();
    same(&a, &b, k, &[]);
    let (x, y) = (&a.stage.tables[k], &b.stage.tables[k]);
    let far = |r: usize| Vec2::new(x.f(X)[r] - y.f(X)[r], x.f(Z)[r] - y.f(Z)[r]).length();
    let worst = x.each().map(far).fold(0.0, f32::max);
    assert!(x.count() < 200 && worst < 0.05, "{worst}");
    let c = a.stage.tables[0].col("grass").unwrap();
    let (x, y) = (a.stage.tables[0].f(c), b.stage.tables[0].f(c));
    assert!(x.iter().zip(y).all(|(x, y)| (x - y).abs() < 0.02));
}
#[test]
fn who_missed_the_start_asks_again() {
    let (mut a, mut b) = (hamlet(3), hamlet(3));
    let (mut h, mut g) = (Host::new(&a, 150.0), Guest::default());
    let to = Viewer { seat: 0, eye: None, bytes: 5000 };
    h.look(&a);
    h.pack(&a, to).unwrap();
    a.step();
    h.look(&a);
    let p = h.pack(&a, to).unwrap();
    assert_eq!(g.hear(&mut b, &p).unwrap(), Heard::Lost);
    assert!(g.hear(&mut b, &p[..p.len() / 2]).is_err());
    h.forget(0);
    h.look(&a);
    assert_eq!(g.hear(&mut b, &h.pack(&a, to).unwrap()).unwrap(), Heard::Anew);
    // Was nicht geht, sagt der Server
    let w = Wish::Build { kind: "castle".into(), at: [0.0, 0.0], yaw: 0.0 };
    let why = a.grant(&w).unwrap_err().to_string();
    assert!(why.contains("castle"), "{why}");
    // Und zwar, bevor ein Skript danach gefragt wird
    assert_eq!(a.knows(&w).unwrap_err().to_string(), why);
    assert!(a.knows(&Wish::DemolishRoad { at: [f32::INFINITY, 0.0] }).is_err() && a.knows(&Wish::Undo).is_ok());
    h.refuse(0, w.what(), why.clone());
    h.look(&a);
    g.hear(&mut b, &h.pack(&a, to).unwrap()).unwrap();
    assert_eq!(g.refused, [("build".to_string(), why)]);
}
