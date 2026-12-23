use super::*;
use crate::{
    line::{Air, Dice, Line, Quality, Wire},
    secret::{Pair, begin},
};
use std::net::SocketAddr;

pub(crate) fn addr(n: u8) -> SocketAddr {
    SocketAddr::from(([10, 0, 0, n], 1000))
}
/// Zwei Seiten, die sich schon kennen
fn pair(most: f64) -> [Conn; 2] {
    let (k, p) = ([0; 32], Pair::new());
    let (mut a, mut b) = (begin(b"x", &k, None).unwrap(), begin(b"x", &k, Some(&p)).unwrap());
    let (mut m, mut t) = ([0; 512], [0; 512]);
    let n = a.write_message(&[], &mut m).unwrap();
    b.read_message(&m[..n], &mut t).unwrap();
    let n = b.write_message(&[], &mut m).unwrap();
    a.read_message(&m[..n], &mut t).unwrap();
    [a, b].map(|x| Conn::new(x.into_stateless_transport_mode().unwrap(), 0, most))
}
fn pump(c: &mut Conn, w: &mut Wire, to: SocketAddr, now: Time) {
    let mut b = [0; 2048];
    while let Some((n, _)) = w.recv(&mut b) {
        c.receive(&b[..n], now);
    }
    assert!(c.read(MOST));
    c.flush(w, to, now);
}
fn bad() -> Quality {
    Quality { loss: 0.1, reorder: 0.1, duplicate: 0.05, delay: 120 * MS, jitter: 15 * MS, limit: 0.0 }
}
#[test]
fn everything_arrives_over_a_bad_line() {
    let [mut a, mut b] = pair(400_000.0);
    let air = Air::new(5, bad());
    let (mut wa, mut wb) = (air.wire(addr(1)), air.wire(addr(2)));
    let mut d = Dice(9);
    let (mut want, mut cards, mut told) = (vec![vec![]; STREAMS], 0, 0);
    for step in 0..60 * 40u64 {
        let now = step * 16_667;
        air.advance(now);
        if step < 1200 {
            let s = d.below(STREAMS as u32) as usize;
            let m: Vec<u8> = (0..d.below(900)).map(|_| d.next() as u8).collect();
            assert!(a.write(s, &m));
            want[s].push(m);
            a.card(Some(step as u32), vec![step as u8; d.below(1000) as usize]);
        }
        pump(&mut a, &mut wa, addr(2), now);
        pump(&mut b, &mut wb, addr(1), now);
        cards += std::mem::take(&mut b.cards).len();
        told += std::mem::take(&mut a.fate).len();
    }
    for (s, w) in want.into_iter().enumerate() {
        let got: Vec<_> = b.letters.iter().filter(|l| l.0 == s).map(|l| l.1.clone()).collect();
        assert!(got == w, "stream {s}: {} of {}", got.len(), w.len());
    }
    assert!(a.is_idle() && told == 1200 && (1000..1150).contains(&cards), "{told} {cards}");
    let rtt = a.rtt() / MS;
    assert!((120..175).contains(&rtt), "{rtt}");
}
#[test]
fn big_cards_are_split_and_a_goodbye_is_heard() {
    let [mut a, mut b] = pair(1e6);
    let air = Air::new(1, Quality::default());
    let (mut wa, mut wb) = (air.wire(addr(1)), air.wire(addr(2)));
    a.card(None, vec![7; 9000]);
    a.card(None, vec![8; 90_000]);
    for k in 0..4 {
        if k == 2 {
            a.close("enough");
        }
        pump(&mut a, &mut wa, addr(2), k * MS);
        air.advance(k * MS);
        pump(&mut b, &mut wb, addr(1), k * MS);
    }
    assert_eq!((b.cards, b.closed.as_deref()), (vec![vec![7; 9000]], Some("enough")));
}
#[test]
fn the_rate_finds_the_bottleneck_and_ignores_random_loss() {
    let run = |q: Quality| {
        let [mut a, mut b] = pair(200_000.0);
        let air = Air::new(5, q);
        let (mut wa, mut wb) = (air.wire(addr(1)), air.wire(addr(2)));
        for step in 0..60 * 30u64 {
            let now = step * 16_667;
            air.advance(now);
            let mut room = a.pace.rate / 60.0;
            while room > 0.0 {
                a.card(None, vec![0; room.min(1000.0) as usize]);
                room -= 1000.0;
            }
            pump(&mut a, &mut wa, addr(2), now);
            pump(&mut b, &mut wb, addr(1), now);
        }
        (a.pace.rate, a.rtt() / MS, a.pace.loss)
    };
    let free = run(Quality { loss: 0.05, delay: 80 * MS, ..Default::default() });
    let tight = run(Quality { limit: 60_000.0, delay: 80 * MS, ..Default::default() });
    println!("{free:?} {tight:?}");
    assert!(free.0 > 150_000.0, "{free:?}");
    assert!((30_000.0..70_000.0).contains(&tight.0) && tight.1 < 300 && tight.2 < 0.1, "{tight:?}");
}
#[test]
fn foreign_and_repeated_packets_do_nothing() {
    let [mut a, mut b] = pair(1e6);
    let [mut x, _] = pair(1e6);
    let air = Air::new(1, Quality::default());
    let (mut wa, mut wb) = (air.wire(addr(1)), air.wire(addr(2)));
    a.card(None, vec![1]);
    a.flush(&mut wa, addr(2), 0);
    x.card(None, vec![2]);
    x.flush(&mut wa, addr(2), 0);
    air.advance(1);
    let mut buf = [0; 2048];
    let mut all = vec![];
    while let Some((n, _)) = wb.recv(&mut buf) {
        all.push(buf[..n].to_vec());
    }
    assert!(b.receive(&all[0], 0) && !b.receive(&all[0], 0) && !b.receive(&all[1], 0));
    let mut d = Dice(4);
    for _ in 0..20_000 {
        let mut p = all[0].clone();
        match d.below(3) {
            0 => p.truncate(d.below(p.len() as u32) as usize),
            1 => p = (0..d.below(1300)).map(|_| d.next() as u8).collect(),
            _ => {
                let k = d.below(p.len() as u32) as usize;
                p[k] ^= 1 << d.below(8);
            }
        }
        assert!(!b.receive(&p, 0));
    }
    assert_eq!(b.cards, vec![vec![1]]);
}
/// Auch wer den Schlüssel hat, kann mit Unsinn nichts zum Absturz bringen
#[test]
fn nonsense_from_a_real_peer_is_harmless() {
    let [a, mut b] = pair(1e6);
    let mut d = Dice(8);
    for n in 0..60_000u64 {
        let len = d.below(80) as usize;
        let mut body: Vec<u8> =
            (0..len).map(|_| if d.chance(0.6) { d.below(6) as u8 } else { d.next() as u8 }).collect();
        if len > 0 && d.chance(0.8) {
            body[0] = 0;
        }
        let mut out = vec![0; 2048];
        out[0] = DATA;
        out[1..3].copy_from_slice(&(n as u16).to_le_bytes());
        let (f, r) = out.split_at_mut(3);
        let len = a.noise.write_message_with_additional_data(n, f, &body, r).unwrap();
        b.receive(&out[..3 + len], n * MS);
        b.read(1000);
        b.cards.clear();
        b.letters.clear();
    }
}
#[test]
fn the_fate_of_a_big_card_is_told_once() {
    let [mut a, mut b] = pair(4e6);
    let air = Air::new(3, Quality { loss: 0.1, delay: 20 * MS, ..Quality::default() });
    let (mut wa, mut wb) = (air.wire(addr(1)), air.wire(addr(2)));
    for step in 0..500u64 {
        let now = step * 16_667;
        air.advance(now);
        if step < 200 {
            a.card(Some(step as u32), vec![step as u8; 4000]);
        }
        pump(&mut a, &mut wa, addr(2), now);
        pump(&mut b, &mut wb, addr(1), now);
    }
    let came = |k: u32| b.cards.iter().any(|c| c.len() == 4000 && c[0] == k as u8);
    assert!(a.fate.iter().filter(|f| f.1).all(|f| came(f.0)));
    let mut told: Vec<u32> = a.fate.iter().map(|f| f.0).collect();
    told.sort();
    assert!(told.into_iter().eq(0..200) && a.split.is_empty());
    a.card(Some(900), vec![0; 90_000]);
    assert_eq!(a.fate.last(), Some(&(900, false)));
}
