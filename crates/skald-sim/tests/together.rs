//! Mehrere rechnen dieselbe Simulation: Aus denselben Befehlen wird überall dasselbe, auch bei dem, der später kommt.
use glam::Vec2;
use skald_sim::{
    Deed, Done, Flat, Sim, SimDesc,
    share::{Heard, Viewer, Wish},
    table::{X, Z},
    together::{Book, Mate, is_together},
    town::col::*,
};

fn read(text: &str) -> SimDesc {
    SimDesc::read(&[("a.toml".into(), text.into())], &[]).unwrap()
}
fn hamlet() -> SimDesc {
    read(&std::fs::read_to_string(concat!(env!("CARGO_MANIFEST_DIR"), "/tests/hamlet.toml")).unwrap())
}
const HERD: &str = "[ground]\narea = [-60, -60, 60, 60]\ncell = 4\n[param]\nluck = 0.02\n[layer.grass]\nstart = 0.5\n\
                    grow = 0.1\nspread = 2\nwind = 3\n[kind.hare]\nstart = 300\nspeed = 3\nfields = { food = 1 }\n\
                    [[rule]]\nfor = \"hare\"\ngo = \"wander()\"\n[[rule]]\nfor = \"hare\"\nevery = 1\n\
                    when = \"chance(luck)\"\nremove = true\n[[rule]]\nfor = \"hare\"\nevery = 1\n\
                    set = { food = \"food * 0.9\" }";
/// Ein Paket weiter, und beim Server vorher ein Schritt
fn round(a: &mut Sim, book: &mut Book, b: &mut Sim, m: &mut Mate, bytes: usize) -> Heard {
    if !a.clock.paused {
        a.step();
    }
    a.events.clear();
    book.look(a);
    let p = book.pack(a, Viewer { seat: 1, eye: None, bytes }).unwrap();
    assert!(is_together(&p));
    let h = m.hear(b, &p).unwrap();
    m.advance(b, a.stage.tick);
    h
}
/// Anhalten und warten, bis der Gast da ist, wo der Server steht
fn meet(a: &mut Sim, book: &mut Book, b: &mut Sim, m: &mut Mate) {
    a.clock.paused = true;
    for _ in 0..3000 {
        round(a, book, b, m, 100_000);
        assert_eq!(m.trouble(), None);
        if m.started && a.clock.tick == b.clock.tick {
            assert_eq!(a.checksum(), b.checksum());
            a.clock.paused = false;
            return;
        }
    }
    panic!("the guest is at {} and never gets to {}", b.clock.tick, a.clock.tick);
}
fn go(s: &mut Sim, d: Deed) {
    s.obey(d).unwrap();
}
fn wish(s: &mut Sim, w: Wish) -> anyhow::Result<Done> {
    s.obey(Deed::Wish(w))
}
#[test]
fn a_town_stays_the_same_for_a_latecomer() {
    let (mut a, mut b) = (Sim::new(hamlet(), &Flat, 3).unwrap(), Sim::new(hamlet(), &Flat, 8).unwrap());
    let (mut book, mut m) = (Book::default(), Mate::default());
    let lane = |x: f32| vec![[x, 0.0], [x, -150.0], [x + 40.0, -200.0]];
    // Bevor er kommt: Auch das lässt sich danach noch zurücknehmen
    (0..200).for_each(|_| a.step());
    let road = |x: f32| Wish::Road { kind: a.town.as_ref().unwrap().roads.names[0].clone(), points: lane(x) };
    let all: Vec<Wish> = (0..30).map(|k| road(-280.0 + k as f32 * 4.0)).collect();
    let lane = all.into_iter().find(|w| wish(&mut a, w.clone()).is_ok()).expect("no lane");
    let Wish::Road { points, .. } = &lane else { unreachable!() };
    let x = points[0][0];
    let mut news = 0;
    let mut sent = 0;
    for k in 0..900_u32 {
        match k {
            20 => go(&mut a, Deed::Money(9999.5f64.to_bits())),
            60..100 => {
                let at = [x + if k % 2 == 0 { -12.0 } else { 12.0 }, -10.0 - (k - 60) as f32 * 3.0];
                let _ = wish(&mut a, Wish::Build { kind: "market".into(), at, yaw: 0.0 });
            }
            300 => {
                let first = a.stage.tables[HOUSES].each().next().unwrap() as u32;
                go(&mut a, Deed::Ignite(first));
            }
            320 => a.blow(Vec2::new(-1.0, 0.4)),
            400 | 401 => assert_eq!(wish(&mut a, Wish::Undo).unwrap(), Done::Yes),
            420 => assert_eq!(wish(&mut a, Wish::Redo).unwrap(), Done::Yes),
            _ => {}
        }
        a.clock.speed = if k < 500 { 1.0 } else { 3.0 };
        news += (round(&mut a, &mut book, &mut b, &mut m, 4000) == Heard::Anew) as u32;
        assert_eq!(m.trouble(), None);
        sent += 1;
    }
    println!("{} people after {sent} messages", b.stage.tables[PEOPLE].count());
    assert_eq!((news, m.loaded()), (1, 1.0));
    meet(&mut a, &mut book, &mut b, &mut m);
    let (t, o) = (a.town.as_ref().unwrap(), b.town.as_ref().unwrap());
    assert_eq!((t.books.money, &t.residents, &t.undo), (o.books.money, &o.residents, &o.undo));
    // Der Server geht, und beide kommen allein genauso weiter
    m.take_over(&mut b);
    for _ in 0..300 {
        a.step();
        b.step();
    }
    assert_eq!(a.checksum(), b.checksum());
}
#[test]
fn a_herd_hears_every_command() {
    let (mut a, mut b) = (Sim::new(read(HERD), &Flat, 1).unwrap(), Sim::new(read(HERD), &Flat, 2).unwrap());
    let (mut book, mut m) = (Book::default(), Mate::default());
    let k = a.table("hare").unwrap();
    let (grass, food) = (a.stage.tables[0].col("grass").unwrap() as u32, a.stage.tables[k].col("food").unwrap() as u32);
    let at = [5.0f32.to_bits(), (-3.0f32).to_bits()];
    for n in 0..400_u32 {
        let ids: Vec<u64> =
            a.stage.tables[k].each().take(40).map(|r| (k as u64) << 32 | a.stage.tables[k].id(r).0 as u64).collect();
        match n % 50 {
            7 => go(&mut a, Deed::Wish(Wish::Send { ids, to: [n as f32 * 0.1, 20.0] })),
            13 => {
                let done = a.obey(Deed::Spawn { table: k as u32, at, yaw: 0, vals: vec![(food, 7.0f32.to_bits())] });
                let Done::New(t, id) = done.unwrap() else { panic!("the table is not full") };
                let row = a.stage.tables[t].at(id).unwrap();
                assert_eq!(a.stage.tables[t].f(food as usize)[row], 7.0);
            }
            19 => go(&mut a, Deed::Paint { col: grass, at, r: 9.0f32.to_bits(), v: 0 }),
            23 => {
                let rows = a.stage.tables[k].rows() as u32;
                let vals = (0..rows).map(|r| (r as f32 * 0.5).to_bits()).collect();
                a.obey(Deed::Write { table: k as u32, col: food, rows, vals }).unwrap();
            }
            31 => go(&mut a, Deed::Param { k: 0, v: (n as f32 * 1e-4).to_bits() }),
            37 => go(&mut a, Deed::Wish(Wish::Halt { ids })),
            41 => {
                let row = a.stage.tables[k].each().last().unwrap() as u32;
                a.obey(Deed::Remove { table: k as u32, row }).unwrap();
            }
            _ => {}
        }
        round(&mut a, &mut book, &mut b, &mut m, 3000);
        assert_eq!(m.trouble(), None);
    }
    meet(&mut a, &mut book, &mut b, &mut m);
    let (t, o) = (&a.stage.tables[k], &b.stage.tables[k]);
    assert_eq!((t.f(X), t.f(Z), t.count()), (o.f(X), o.f(Z), o.count()));
    // Was es nicht gibt, ändert nichts und bringt niemanden aus dem Tritt
    assert!(a.obey(Deed::Set { table: 9, row: 0, col: 0, v: 0 }).is_err());
    let (none, table, row) = (f32::NAN.to_bits(), k as u32, a.stage.tables[k].each().next().unwrap() as u32);
    let before = a.checksum();
    for d in [
        Deed::Set { table, row, col: X as u32, v: none },
        Deed::Set { table, row, col: food, v: none },
        Deed::Set { table, row, col: Z as u32, v: f32::INFINITY.to_bits() },
        Deed::Spawn { table, at: [none, 0], yaw: 0, vals: vec![] },
        Deed::Paint { col: grass, at: [0, none], r: 9.0f32.to_bits(), v: 0 },
        Deed::Param { k: 0, v: none },
    ] {
        let why = a.obey(d.clone()).unwrap_err().to_string();
        assert!(why.contains("divided by zero"), "{d:?}: {why}");
    }
    assert_eq!(a.checksum(), before);
    meet(&mut a, &mut book, &mut b, &mut m);
}
#[test]
fn who_drifts_off_is_told_where() {
    // Niemand stirbt: Sonst verschwände vielleicht gerade der, um den es geht
    let text = HERD.replace("luck = 0.02", "luck = 0");
    let (mut a, mut b) = (Sim::new(read(&text), &Flat, 1).unwrap(), Sim::new(read(&text), &Flat, 1).unwrap());
    let (mut book, mut m) = (Book::default(), Mate::default());
    let k = b.table("hare").unwrap();
    let food = b.stage.tables[k].col("food").unwrap();
    for turn in 0..3 {
        for _ in 0..100 {
            round(&mut a, &mut book, &mut b, &mut m, 5000);
        }
        assert_eq!(m.trouble(), None);
        let row = b.stage.tables[k].each().next().unwrap();
        b.stage.tables[k].f_mut(food)[row] += 1.0;
        for _ in 0..100 {
            round(&mut a, &mut book, &mut b, &mut m, 5000);
        }
        let (why, wish) = m.trouble().expect("nobody noticed");
        assert!(why.contains("hare.food"), "{why}");
        // Beim dritten Mal lieber nur noch zusehen
        assert_eq!(wish, if turn < 2 { Wish::Again } else { Wish::News });
        book.forget(1);
    }
}
#[test]
fn other_rules_cannot_calculate_along() {
    let (mut a, mut b) = (Sim::new(read(HERD), &Flat, 1).unwrap(), Sim::new(read(HERD), &Flat, 1).unwrap());
    b.desc.param.insert("luck".into(), 0.5);
    let (mut book, mut m) = (Book::default(), Mate::default());
    round(&mut a, &mut book, &mut b, &mut m, 5000);
    assert_eq!(m.trouble().map(|t| t.1), Some(Wish::News));
    round(&mut a, &mut book, &mut b, &mut m, 5000);
    assert!(!m.started && m.trouble().is_none());
    // Wer den Anfang verpasst hat, bittet darum. Was kaputt ist, wird abgelehnt
    let mut late = Mate::default();
    let p = book.pack(&mut a, Viewer { seat: 1, eye: None, bytes: 5000 }).unwrap();
    assert_eq!(late.hear(&mut b, &p).unwrap(), Heard::Lost);
    assert!(late.hear(&mut b, &p[..p.len() / 2]).is_err() && late.hear(&mut b, b"skaldtg1").is_err());
    // Geht der Letzte, schreibt niemand mehr mit
    book.forget(1);
    (0..500).for_each(|_| a.step());
    book.look(&mut a);
    assert!(book.is_empty());
    let w = Wish::Build { kind: "castle".into(), at: [0.0, 0.0], yaw: 0.0 };
    assert!(a.grant(&w).unwrap_err().to_string().contains("no town"));
}
