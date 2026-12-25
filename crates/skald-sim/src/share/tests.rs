use super::{Guest, Heard, Host, Viewer, Wish};
use crate::{
    Flat, Sim, SimDesc,
    chance::mix,
    deed::Deed,
    ground::{HEIGHT, WALK},
    save::pack::{Body, Raw, pack},
    together::{Book, Mate},
};
use glam::Vec2;
use std::panic::{AssertUnwindSafe, catch_unwind};

const HERD: &str = "[ground]\narea = [-60, -60, 60, 60]\ncell = 4\n[param]\nluck = 0.02\n[layer.grass]\nstart = 0.5\n\
                    grow = 0.1\nspread = 2\n[goal.home]\npos = [10, 0, 10]\n[kind.hare]\nstart = 200\nspeed = 3\n\
                    fields = { food = 1, mood = { choice = [\"calm\", \"wild\"] } }\n\
                    [[rule]]\nfor = \"hare\"\ngo = \"wander()\"\n\
                    [[rule]]\nfor = \"hare\"\nevery = 1\nset = { food = \"food * 0.9\" }";
const TOWN: &str = include_str!("../../tests/hamlet.toml");
const WORKS: &str = include_str!("../../tests/works.toml");

struct Chance(u64);
impl Chance {
    fn below(&mut self, n: usize) -> usize {
        self.0 += 1;
        (mix(self.0) % n.max(1) as u64) as usize
    }
}
fn sim(text: &str, seed: u64) -> Sim {
    Sim::new(SimDesc::read(&[("a.toml".into(), text.into())], &[]).unwrap(), &Flat, seed).unwrap()
}
fn number(b: &[u8], at: usize) -> usize {
    u32::from_le_bytes(b[at..at + 4].try_into().unwrap()) as usize
}
fn opened(b: &[u8]) -> Vec<u8> {
    let size = (0..number(b, 8)).map(|k| number(b, 12 + k * 8)).sum();
    Body::open(b, usize::MAX).unwrap().text(size).unwrap().to_vec()
}
fn changed(c: &mut Chance, b: &[u8]) -> Vec<u8> {
    let mut all = opened(b);
    let text = 4 + number(&all, 0);
    for _ in 0..1 + c.below(12) {
        let k = if c.below(2) == 0 { 4 + c.below(text - 4) } else { c.below(all.len()) };
        if all[k].is_ascii_digit() {
            all[k] = b'0' + c.below(10) as u8;
        } else if k >= text {
            all[k] = c.below(256) as u8;
        }
    }
    pack(&[Raw::Text(&all)]).unwrap()
}
fn changed_together(c: &mut Chance, b: &[u8]) -> Vec<u8> {
    let (piece, rest) = b[12..].split_at(number(b, 8));
    let (mut piece, mut rest) = (piece.to_vec(), rest.to_vec());
    if piece.is_empty() || c.below(2) == 0 {
        rest = changed(c, &rest);
    } else {
        piece = changed(c, &piece);
        let all = opened(&rest);
        let text = 4 + number(&all, 0);
        let mut head: serde_json::Value = serde_json::from_slice(&all[4..text]).unwrap();
        head["start"]["size"] = piece.len().into();
        let head = serde_json::to_vec(&head).unwrap();
        let size = (head.len() as u32).to_le_bytes();
        rest = pack(&[Raw::Text(&size), Raw::Text(&head), Raw::Text(&all[text..])]).unwrap();
    }
    let size = (piece.len() as u32).to_le_bytes();
    [&b[..8], &size[..], &piece[..], &rest[..]].concat()
}
fn busy(s: &mut Sim, k: u32) {
    let at = [k as f32 * 3.0 - 40.0, -10.0];
    let Ok(table) = s.table("hare") else {
        let road = s.town.as_ref().map_or(String::new(), |t| t.roads.names[0].clone());
        let _ = s.obey(Deed::Wish(match k % 5 {
            0 => Wish::Road { kind: road, points: vec![at, [at[0], -90.0]] },
            1 | 2 => Wish::Build { kind: "market".into(), at, yaw: 0.0 },
            3 => Wish::Undo,
            _ => Wish::Redo,
        }));
        return;
    };
    let (t, grass) = (&s.stage.tables[table], s.stage.tables[0].col("grass").unwrap() as u32);
    let (food, mood) = (t.col("food").unwrap() as u32, t.col("mood").unwrap() as u32);
    let ids = t.each().take(9).map(|r| (table as u64) << 32 | t.id(r).0 as u64).collect();
    let (rows, spot, table) = (t.rows() as u32, at.map(f32::to_bits), table as u32);
    let _ = s.obey(match k % 5 {
        0 => Deed::Spawn { table, at: spot, yaw: 0, vals: vec![(food, 2.0_f32.to_bits()), (mood, 1)] },
        1 => Deed::Write { table, col: mood, rows, vals: vec![1; rows as usize] },
        2 => Deed::Paint { col: grass, at: spot, r: 9.0_f32.to_bits(), v: 0 },
        3 => Deed::Wish(Wish::Send { ids, to: at }),
        _ => Deed::Remove { table, row: k },
    });
}
fn runs(work: impl FnOnce()) -> bool {
    catch_unwind(AssertUnwindSafe(work)).is_ok()
}
#[test]
fn a_changed_message_is_refused_or_harmless() {
    let mut broken = vec![];
    for (name, text) in [("herd", HERD), ("town", TOWN), ("works", WORKS)] {
        let mut a = sim(text, 3);
        (0..60).for_each(|_| a.step());
        for seed in 0..16 {
            let mut c = Chance(seed * 1000);
            let (mut b, mut host, mut guest) = (sim(text, 8), Host::new(&a, 150.0), Guest::default());
            for k in 0..30 {
                a.step();
                busy(&mut a, k);
                host.note(&std::mem::take(&mut a.events));
                host.look(&a);
                let mut p = host.pack(&a, Viewer { seat: 1, eye: Some(Vec2::ZERO), bytes: 20_000 }).unwrap();
                if k as u64 >= seed % 4 * 3 && c.below(2) == 0 {
                    p = changed(&mut c, &p);
                }
                let mut heard = Err(anyhow::anyhow!("nothing"));
                let good = runs(|| {
                    heard = guest.hear(&mut b, &p);
                    guest.advance(&mut b, a.stage.tick);
                });
                if !good {
                    broken.push(format!("{name}, news, seed {seed}, message {k}"));
                    (b, guest) = (sim(text, 8), Guest::default());
                }
                if !good || !matches!(heard, Ok(Heard::More | Heard::Anew)) {
                    host.forget(1);
                }
            }
            if !runs(|| {
                guest.take_over(&mut b);
                (0..40).for_each(|_| b.step());
            }) {
                broken.push(format!("{name}, news, seed {seed}, afterwards"));
            }
        }
        for seed in 0..16 {
            let mut c = Chance(seed * 1000 + 500);
            let (mut b, mut book, mut mate) = (sim(text, 8), Book::default(), Mate::default());
            for k in 0..30 {
                a.step();
                busy(&mut a, k);
                a.events.clear();
                book.look(&mut a);
                let mut p = book.pack(&mut a, Viewer { seat: 1, eye: None, bytes: 1 << 20 }).unwrap();
                if k as u64 >= seed % 4 * 3 && c.below(2) == 0 {
                    p = changed_together(&mut c, &p);
                }
                let mut again = true;
                let good = runs(|| {
                    let heard = mate.hear(&mut b, &p);
                    mate.advance(&mut b, a.stage.tick);
                    again = mate.trouble().is_some() || !matches!(heard, Ok(Heard::More | Heard::Anew));
                });
                if !good {
                    broken.push(format!("{name}, together, seed {seed}, message {k}"));
                    (b, mate) = (sim(text, 8), Mate::default());
                }
                if again {
                    book.forget(1);
                }
            }
            if !runs(|| {
                mate.take_over(&mut b);
                (0..40).for_each(|_| b.step());
            }) {
                broken.push(format!("{name}, together, seed {seed}, afterwards"));
            }
        }
    }
    assert!(broken.is_empty(), "{broken:#?}");
}
#[test]
fn a_command_reaches_only_what_scripts_may_change() {
    let mut s = sim(HERD, 1);
    let table = s.table("hare").unwrap() as u32;
    let (at, r, one) = ([0; 2], 9.0_f32.to_bits(), 1.0_f32.to_bits());
    let mood = s.stage.tables[table as usize].col("mood").unwrap() as u32;
    assert!(s.obey(Deed::Set { table: 0, row: 0, col: HEIGHT as u32, v: one }).is_err());
    assert!(s.obey(Deed::Paint { col: WALK as u32, at, r, v: 0 }).is_err());
    assert!(s.obey(Deed::Set { table, row: 0, col: mood, v: 1 }).is_ok());
    assert!(s.obey(Deed::Set { table, row: 1, col: mood, v: 2 }).is_err());
    let rows = s.stage.tables[table as usize].rows() as u32;
    s.obey(Deed::Write { table, col: mood, rows, vals: vec![7; rows as usize] }).unwrap();
    assert_eq!(s.stage.tables[table as usize].u(mood as usize)[..3], [1, 0, 0]);
    assert!(s.stage.tables[0].f(WALK).iter().all(|w| *w == 1.0));
}
#[test]
fn an_emptied_simulation_can_start_again() {
    for text in [HERD, TOWN, WORKS] {
        let (mut a, mut b) = (sim(text, 3), sim(text, 8));
        (0..60).for_each(|_| a.step());
        b.blank();
        (0..5).for_each(|_| b.step());
        let (mut book, mut mate) = (Book::default(), Mate::default());
        for _ in 0..40 {
            a.step();
            book.look(&mut a);
            let p = book.pack(&mut a, Viewer { seat: 1, eye: None, bytes: 1 << 20 }).unwrap();
            mate.hear(&mut b, &p).unwrap();
            mate.advance(&mut b, a.stage.tick);
            assert_eq!(mate.trouble(), None);
        }
        assert!(mate.started && b.clock.tick > 60);
    }
}
