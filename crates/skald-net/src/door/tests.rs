use super::*;
use crate::{
    conn::{BULK, TALK},
    line::{Air, Dice, Line, MS, Quality, SEC, Time, Wire},
    secret::Pair,
};
use std::net::SocketAddr;

fn addr(n: u8) -> SocketAddr {
    SocketAddr::from(([10, 0, 0, n], 1000))
}
fn rules(players: usize) -> Rules {
    Rules {
        game: 7,
        version: 3,
        players,
        password: password("elk"),
        tokens: None,
        rate: 1e6,
        grace: 20 * SEC,
        pair: Pair::new(),
    }
}
fn wish(name: &str) -> Wish {
    Wish {
        to: addr(1),
        key: None,
        password: password("elk"),
        game: 7,
        version: 3,
        name: name.into(),
        token: String::new(),
        rate: 1e6,
        grace: 20 * SEC,
        meet: None,
    }
}
struct Stage {
    air: Air,
    host: (Host, Wire),
    guests: Vec<(Guest, Wire)>,
    now: Time,
}
impl Stage {
    fn new(r: Rules, wishes: Vec<Wish>, q: Quality) -> Self {
        let air = Air::new(1, q);
        let host = (Host::new(r), air.wire(addr(1)));
        let guest = |(k, w)| (Guest::new(w, 0), air.wire(addr(2 + k as u8)));
        let guests = wishes.into_iter().enumerate().map(guest).collect();
        Self { air, host, guests, now: 0 }
    }
    fn run(&mut self, secs: f64) {
        for _ in 0..(secs * 60.0) as u32 {
            self.now += 16_667;
            self.air.advance(self.now);
            self.host.0.pump(&mut self.host.1, self.now);
            self.host.0.flush(&mut self.host.1, self.now);
            for (g, w) in &mut self.guests {
                g.pump(w, self.now);
                g.flush(w, self.now);
            }
        }
    }
    fn over(&self, k: usize) -> &str {
        match &self.guests[k].0.phase {
            Phase::Over(w) => w,
            p => panic!("{p:?}"),
        }
    }
}
#[test]
fn guests_get_seats_over_a_bad_line_and_talk() {
    let bad = Quality { loss: 0.2, delay: 100 * MS, jitter: 20 * MS, duplicate: 0.1, reorder: 0.1, limit: 0.0 };
    let mut s = Stage::new(rules(3), ["Ada", "\u{7}Bo ", "", "late"].map(wish).to_vec(), bad);
    assert_eq!(s.host.0.sit("me"), Some(0));
    s.host.0.rules.players = 4;
    s.run(6.0);
    let seats: Vec<_> = s.guests.iter().map(|g| g.0.phase.clone()).collect();
    assert_eq!(seats.iter().filter(|p| matches!(p, Phase::In(_))).count(), 2, "{seats:?}");
    let out = seats.iter().position(|p| matches!(p, Phase::Over(_))).unwrap();
    assert_eq!(s.over(out), "the game is full");
    let mut names: Vec<_> = s.host.0.taken().filter_map(|k| s.host.0.name(k)).collect();
    names.sort();
    assert!(names.iter().all(|n| ["Ada", "Bo", "Player", "late", "me"].contains(n)) && names.len() == 3, "{names:?}");
    let k = seats.iter().position(|p| matches!(p, Phase::In(_))).unwrap();
    let Phase::In(seat) = seats[k] else { unreachable!() };
    s.guests[k].0.conn().unwrap().write(TALK, b"hello");
    s.host.0.conn(seat).unwrap().write(BULK, &vec![5; 200_000]);
    s.run(6.0);
    assert!(s.host.0.news.contains(&News::Letter { seat, stream: TALK, data: b"hello".to_vec() }));
    assert!(s.guests[k].0.news.contains(&News::Letter { seat: 0, stream: BULK, data: vec![5; 200_000] }));
}
#[test]
fn a_bot_makes_room_for_a_person() {
    let mut s = Stage::new(rules(3), ["Ada", "Bo"].map(wish).to_vec(), Quality::default());
    assert_eq!(s.host.0.sit("me"), Some(0));
    assert!(s.host.0.sit_at(1, "bot 1", true) && s.host.0.sit_at(2, "bot 2", true));
    assert!(!s.host.0.sit_at(2, "bot 3", true));
    s.run(4.0);
    let mut seats: Vec<_> = s.guests.iter().map(|g| g.0.phase.clone()).collect();
    seats.sort_by_key(|p| if let Phase::In(k) = p { *k } else { 99 });
    assert!(matches!(seats[..], [Phase::In(1), Phase::In(2)]), "{seats:?}");
}
#[test]
fn a_broken_line_keeps_the_seat() {
    let mut s = Stage::new(rules(2), vec![wish("Ada"), wish("Bo")], Quality { delay: 40 * MS, ..Default::default() });
    s.run(1.0);
    let Phase::In(seat) = s.guests[0].0.phase else { panic!() };
    s.air.set(addr(2), Quality { loss: 1.0, ..Default::default() });
    s.run(7.0);
    assert!(s.host.0.news.contains(&News::Lost { seat }));
    s.air.set(addr(2), Quality::default());
    s.run(2.0);
    assert!(s.host.0.news.contains(&News::Joined { seat, again: true }) && s.guests[0].0.phase == Phase::In(seat));
    s.air.set(addr(2), Quality { loss: 1.0, ..Default::default() });
    s.run(28.0);
    assert!(s.host.0.news.contains(&News::Left { seat, why: "timeout".into() }));
    assert_eq!(s.over(0), "timeout");
    // Der andere hört vom Ende
    let (h, w) = &mut s.host;
    h.close("host left", w, s.now);
    s.run(0.5);
    assert_eq!(s.over(1), "host left");
}
#[test]
fn wrong_guests_stay_outside() {
    let mut r = rules(4);
    let key = crate::secret::from_text("t", "k");
    r.tokens = Some(key);
    let good = Wish { token: stamp(&key, "Real", "77", u64::MAX), ..wish("Fake") };
    let list = vec![
        Wish { password: password("moose"), ..wish("a") },
        Wish { game: 8, ..wish("b") },
        Wish { version: 4, ..wish("c") },
        wish("d"),
        Wish { key: Some([1; 32]), ..wish("e") },
        Wish { to: addr(99), ..wish("f") },
        good.clone(),
    ];
    let mut s = Stage::new(r, list, Quality { delay: 40 * MS, ..Default::default() });
    s.run(9.0);
    let why: Vec<_> = (0..6).map(|k| s.over(k).to_string()).collect();
    let words = ["password", "another game", "files", "token", "key", "nobody"];
    assert!(why.iter().zip(words).all(|(w, p)| w.contains(p)), "{why:?}");
    let Phase::In(seat) = s.guests[6].0.phase else { panic!("{:?}", s.guests[6].0.phase) };
    assert_eq!((s.host.0.name(seat), s.host.0.note(seat)), (Some("Real"), Some("77")));
    s.guests = vec![(Guest::new(good, s.now), s.air.wire(addr(50)))];
    s.run(2.0);
    assert!(s.over(0).contains("already used"));
}
#[test]
fn strangers_get_less_than_they_send_and_cost_no_memory() {
    let air = Air::new(1, Quality::default());
    let (mut h, mut w) = (Host::new(rules(4)), air.wire(addr(1)));
    h.info = Some(Info { name: "x".repeat(90), scene: "y".repeat(90), ..Default::default() });
    let mut d = Dice(2);
    let mut b = [0; 2048];
    for n in 0..30_000u64 {
        let mut p = match d.below(4) {
            0 => ask(7, n),
            1 => {
                let noise = vec![1; 48];
                greet::knock(&greet::Knock { version: 1, game: 7, nonce: n, cookie: [n as u8; 16], noise })
            }
            _ => (0..d.below(1300)).map(|_| d.next() as u8).collect(),
        };
        if d.chance(0.5) && !p.is_empty() {
            let k = d.below(p.len() as u32) as usize;
            p[k] = d.next() as u8;
        }
        if d.chance(0.5) && !p.is_empty() {
            p[0] = [0x10, 0x14, 0x40][d.below(3) as usize];
        }
        let from = SocketAddr::from(([1, 2, (n >> 8) as u8, n as u8], 5));
        let mut back = air.wire(from);
        h.take(&p, from, &mut w, n * 100);
        air.advance(n * 100 + 1);
        let got: usize = std::iter::from_fn(|| back.recv(&mut b)).map(|r| r.0).sum();
        assert!(got <= p.len(), "{got} for {}", p.len());
    }
    assert!(h.pending.is_empty() && h.at.is_empty());
}
#[test]
fn games_can_be_found() {
    let air = Air::new(1, Quality::default());
    let (mut h, mut w, mut me) = (Host::new(rules(4)), air.wire(addr(1)), air.wire(addr(2)));
    let i = Info {
        name: "Friday".into(),
        scene: "arena".into(),
        players: 1,
        most: 4,
        locked: true,
        key: [9; 32],
        version: 3,
    };
    h.info = Some(i.clone());
    me.send(addr(1), &ask(7, 44));
    air.advance(1);
    h.pump(&mut w, 1);
    air.advance(2);
    let mut b = [0; 2048];
    let (n, _) = me.recv(&mut b).unwrap();
    assert_eq!(read_tell(&b[..n]), Ok((44, i)));
}
