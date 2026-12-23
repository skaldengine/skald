use super::*;
use crate::{
    bits::{Reader, Writer},
    line::{Air, Dice, Line, MS, Quality, Time, Wire},
};
use std::net::SocketAddr;

const RATE: f64 = 60.0;
/// Ein winziges Spiel, das jede falsche Eingabe für immer verrät
#[derive(Clone, Default, PartialEq, Debug)]
struct Toy(u64);
impl Toy {
    fn step(&mut self, b: &[Beat]) {
        for (k, b) in b.iter().enumerate() {
            let v =
                b.here as u64 | (b.press.down as u64) << 1 | (b.press.mv[0] as u64) << 32 | (b.talk.len() as u64) << 20;
            self.0 = (self.0 ^ v.wrapping_mul(k as u64 + 77)).wrapping_mul(0x100_0000_01B3).rotate_left(9);
        }
    }
}
struct Seat {
    roll: Roll,
    wire: Wire,
    past: Vec<Toy>,
    dice: Dice,
    /// Schritte, die noch einmal gerechnet wurden
    again: u32,
    stalls: u32,
    time: f64,
    said: u32,
    heard: u32,
}
fn addr(k: usize) -> SocketAddr {
    SocketAddr::from(([10, 0, 0, k as u8 + 1], 1))
}
impl Seat {
    fn new(k: usize, n: usize, window: u32, air: &Air) -> Self {
        let roll = Roll::new(n, Some(k), k == 0, window);
        let (past, dice) = (vec![Toy::default()], Dice(k as u64));
        Self { roll, wire: air.wire(addr(k)), past, dice, again: 0, stalls: 0, time: 0.0, said: 0, heard: 0 }
    }
    fn simulate(&mut self, t: u32) {
        let b = self.roll.step(t);
        self.past.truncate(t as usize + 1);
        let mut s = self.past[t as usize].clone();
        s.step(&b);
        self.past.push(s);
    }
    fn frame(&mut self, now: Time, rtt: Time, stop: u32) {
        let mut buf = [0; 2048];
        while let Some((n, from)) = self.wire.recv(&mut buf) {
            let mut r = Reader::new(&buf[..n]);
            let k = (0..8).find(|k| addr(*k) == from).unwrap();
            if self.roll.host {
                self.roll.read_guest(k, &mut r).unwrap()
            } else {
                self.roll.read_host(&mut r, now, rtt, RATE).unwrap()
            }
        }
        let host = self.roll.host;
        self.time += 1.0;
        let due = if host { self.time - self.roll.tick as f64 } else { self.roll.behind(now, RATE).unwrap_or(0.0) };
        for _ in 0..due.clamp(0.0, 3.0) as u32 {
            if self.roll.tick >= stop {
                break;
            }
            if !self.roll.may_step() {
                self.stalls += 1;
                break;
            }
            let mut b = self.roll.beats(self.roll.tick)[self.roll.me.unwrap()].held();
            b.here = true;
            if self.dice.chance(0.15) {
                b.press.down ^= 1 << self.dice.below(5);
                b.press.mv[0] = self.dice.next() as i8 / 2;
            }
            if self.dice.chance(0.02) && self.roll.tick + 200 < stop {
                self.said += 1;
                assert!(self.roll.say(vec![3; 1 + self.dice.below(90) as usize]));
            }
            self.roll.press(b, 1);
            self.simulate(self.roll.tick);
        }
        self.roll.decide();
        if let Some(w) = self.roll.wrong() {
            for t in w..self.roll.tick {
                self.simulate(t);
                self.again += 1;
            }
        }
        for k in 0..self.roll.tracks.len() {
            let mut w = Writer::new();
            if host && k > 0 && self.roll.write_host(k, &mut w).is_some() {
                self.wire.send(addr(k), &w.done());
            } else if !host && k == 0 {
                self.roll.write_guest(&mut w);
                self.wire.send(addr(0), &w.done());
            }
        }
    }
}
fn game(n: usize, q: Quality, window: u32) -> Vec<Seat> {
    let air = Air::new(11, q);
    let mut all: Vec<Seat> = (0..n).map(|k| Seat::new(k, n, window, &air)).collect();
    all[0].roll.press(Beat { here: true, ..Default::default() }, 0);
    (1..n).for_each(|k| all[0].roll.seat(k, true, b""));
    // Die Gäste kennen schon, was am Anfang feststeht
    let start = all[0].roll.write_round();
    all[1..].iter_mut().for_each(|s| s.roll.read_round(start.0, &start.1).unwrap());
    let stop = 1500;
    for f in 0..stop as u64 + 300 {
        let now = f * 16_667;
        air.advance(now);
        all.iter_mut().for_each(|s| s.frame(now, q.delay, stop));
    }
    for s in &mut all {
        s.heard =
            (0..stop).map(|t| s.roll.tracks[s.roll.me.unwrap()].at(t).talk).filter(|t| !t.is_empty()).count() as u32;
    }
    for s in &all {
        let (r, me) = (&s.roll, s.roll.me);
        println!("{me:?}: tick {} sure {} again {} stalls {} late {}", r.tick, r.sure(), s.again, s.stalls, r.late);
        assert!(r.tick == stop && r.sure() >= stop, "{me:?}: {} {}", r.tick, r.sure());
        assert_eq!(s.past[stop as usize], all[0].past[stop as usize], "{me:?}");
        assert!(s.said > 5 && s.heard == s.said, "{} {}", s.said, s.heard);
    }
    all
}
#[test]
fn everybody_computes_the_same_in_the_end() {
    game(2, Quality::default(), 10);
    let bad = Quality { loss: 0.1, delay: 80 * MS, jitter: 10 * MS, reorder: 0.1, duplicate: 0.05, limit: 0.0 };
    let all = game(4, bad, 10);
    assert!(all.iter().all(|s| s.stalls < 20) && all[0].roll.late < 60, "{}", all[0].roll.late);
    // So weit weg, dass die Eingaben ohne Vorlauf immer zu spät kämen
    let far = game(3, Quality { delay: 500 * MS, loss: 0.02, ..Default::default() }, 6);
    assert!(far[0].roll.late < 500, "{}", far[0].roll.late);
}
#[test]
fn somebody_joins_late_and_somebody_leaves() {
    let air = Air::new(1, Quality::default());
    let mut a = Seat::new(0, 3, 8, &air);
    a.roll.press(Beat { here: true, ..Default::default() }, 0);
    (0..200).for_each(|k| a.frame(k * 16_667, 0, 9999));
    a.roll.seat(2, true, b"Ada");
    a.roll.quiet(2);
    (200..260).for_each(|k| a.frame(k * 16_667, 0, 9999));
    let (to, data) = a.roll.write_round();
    println!("{} bytes for {to} steps", data.len());
    let mut b = Seat::new(2, 3, 8, &air);
    b.roll.read_round(to, &data).unwrap();
    (0..to).for_each(|t| b.simulate(t));
    assert_eq!(b.past[to as usize], a.past[to as usize]);
    let seen = (0..to).filter(|t| b.roll.tracks[2].at(*t).here).count();
    assert!((50..62).contains(&seen), "{seen}");
    // Er spielt allein weiter
    b.roll.lead();
    assert!((0..to).any(|t| b.roll.tracks[2].at(t).talk == b"Ada"));
    b.roll.press(Beat { here: true, ..Default::default() }, 0);
    b.roll.decide();
    b.simulate(b.roll.tick);
    b.roll.decide();
    assert!(b.roll.sure() == b.roll.tick && !b.roll.tracks[0].at(b.roll.tick).here, "{}", b.roll.sure());
}
#[test]
fn nonsense_is_refused() {
    let mut r = Roll::new(3, Some(0), true, 8);
    r.tick = 50;
    r.seat(1, true, b"");
    r.press(Beat::default(), 0);
    let mut g = Roll::new(3, Some(1), false, 8);
    let mut d = Dice(3);
    let mut w = Writer::new();
    g.press(Beat { here: true, talk: vec![1; 9], ..Default::default() }, 5);
    g.write_guest(&mut w);
    let good = w.done();
    for _ in 0..20_000 {
        let mut p = good.clone();
        for _ in 0..1 + d.below(5) {
            let k = d.below(p.len() as u32) as usize;
            p[k] = d.next() as u8;
        }
        let _ = r.read_guest(1, &mut Reader::new(&p));
        let _ = g.read_host(&mut Reader::new(&p), 0, 0, RATE);
        assert!(r.tracks[1].have < 200);
        g = Roll::new(3, Some(1), false, 8);
    }
}
