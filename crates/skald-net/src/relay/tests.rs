mod desk;

use super::*;
use crate::{
    conn::{BULK, TALK},
    door::{Guest, Host, LEFT, News, Phase, Rules, Wish, password},
    line::{Air, Line, MS, Quality, SEC, Time, Wire},
    secret::{Pair, handed},
};
use std::{
    cell::{Cell, RefCell},
    collections::HashSet,
    rc::Rc,
};

const RELAY: SocketAddr = SocketAddr::V4(SocketAddrV4::new(Ipv4Addr::new(9, 9, 9, 9), PORT));

fn addr(n: u8) -> SocketAddr {
    SocketAddr::from(([10, 0, 0, n], 1000))
}
/// Was ein Router von draußen hereinlässt
#[derive(Clone, Copy, PartialEq)]
enum Router {
    /// Antworten von jedem, an den schon etwas hinausging
    Kind,
    /// Nur vom Vermittler
    Strict,
}
/// Der Anschluss hinter einem Router. Von außen lässt sich drehen, was er hereinlässt und welche Adresse er hat
#[derive(Clone)]
struct Home {
    wire: Rc<RefCell<Wire>>,
    router: Rc<Cell<Router>>,
    open: Rc<RefCell<HashSet<SocketAddr>>>,
}
impl Line for Home {
    fn send(&mut self, to: SocketAddr, data: &[u8]) {
        self.open.borrow_mut().insert(to);
        self.wire.borrow_mut().send(to, data);
    }
    fn recv(&mut self, buf: &mut [u8]) -> Option<(usize, SocketAddr)> {
        loop {
            let (n, from) = self.wire.borrow_mut().recv(buf)?;
            let kind = self.router.get() == Router::Kind && self.open.borrow().contains(&from);
            if kind || from == RELAY {
                return Some((n, from));
            }
        }
    }
}
fn rules(pair: Pair) -> Rules {
    Rules {
        game: 7,
        version: 3,
        players: 4,
        watchers: 0..0,
        per_address: 0,
        password: password("elk"),
        tokens: None,
        rate: 1e5,
        grace: 20 * SEC,
        pair,
    }
}
struct Stage {
    air: Air,
    desk: (Relay, Wire),
    host: (Host, Bridge),
    guests: Vec<(Guest, Bridge)>,
    homes: Vec<Home>,
    now: Time,
}
impl Stage {
    /// Ein Gastgeber mit seinem Raum und einer Leitung von 40 ms
    fn new(router: Router, direct: bool) -> Self {
        let air = Air::new(5, Quality { delay: 40 * MS, ..Default::default() });
        let desk = (Relay::new(Limits::default()), air.wire(RELAY));
        let home = Self::home(&air, 1, router);
        let host = (Host::new(rules(Pair::new())), Bridge::open(Box::new(home.clone()), RELAY, direct));
        let mut s = Self { air, desk, host, guests: vec![], homes: vec![home], now: 0 };
        s.run(1.0);
        s
    }
    fn home(air: &Air, n: u8, router: Router) -> Home {
        let wire = Rc::new(RefCell::new(air.wire(addr(n))));
        Home { wire, router: Rc::new(Cell::new(router)), open: Rc::default() }
    }
    fn code(&self) -> Code {
        self.host.1.code().expect("the relay has the room")
    }
    fn enter(&mut self, code: Code, router: Router) -> usize {
        let home = Self::home(&self.air, 2 + self.guests.len() as u8, router);
        let line = Bridge::enter(Box::new(home.clone()), RELAY, code, true);
        let wish = Wish {
            to: HOST,
            key: None,
            password: password("elk"),
            game: 7,
            version: 3,
            name: format!("guest {}", self.guests.len()),
            token: String::new(),
            rate: 1e5,
            grace: 20 * SEC,
            meet: None,
            watch: false,
            known: vec![],
            heir: None,
            own: None,
            room: Some(line.key()),
        };
        self.homes.push(home);
        self.guests.push((Guest::new(wish, self.now), line));
        self.guests.len() - 1
    }
    fn run(&mut self, secs: f64) {
        for _ in 0..(secs * 60.0) as u32 {
            self.now += 16_667;
            self.air.advance(self.now);
            self.desk.0.pump(&mut self.desk.1, self.now);
            self.host.0.pump(&mut self.host.1, self.now);
            self.host.0.flush(&mut self.host.1, self.now);
            for (g, l) in &mut self.guests {
                g.pump(l, self.now);
                g.flush(l, self.now);
            }
        }
    }
    fn seat(&self, k: usize) -> usize {
        match &self.guests[k].0.phase {
            Phase::In(s) => *s,
            p => panic!("{p:?}"),
        }
    }
    /// Beide Richtungen, viel und wenig
    fn talk(&mut self, k: usize) {
        let seat = self.seat(k);
        self.guests[k].0.conn().unwrap().write(TALK, b"hello");
        self.host.0.conn(seat).unwrap().write(BULK, &vec![5; 50_000]);
        self.run(3.0);
        assert!(self.host.0.news.contains(&News::Letter { seat, stream: TALK, data: b"hello".to_vec() }));
        assert!(self.guests[k].0.news.contains(&News::Letter { seat: 0, stream: BULK, data: vec![5; 50_000] }));
    }
}
#[test]
fn two_behind_routers_find_each_other_and_need_nobody_else() {
    let mut s = Stage::new(Router::Kind, true);
    let k = s.enter(s.code(), Router::Kind);
    s.run(3.0);
    s.talk(k);
    assert_eq!((s.host.1.ways(), s.guests[k].1.ways()), ((1, 0), (1, 0)));
    let passed = s.desk.0.passed;
    s.talk(k);
    assert_eq!(s.desk.0.passed, passed);
}
#[test]
fn what_no_router_lets_through_goes_over_the_relay() {
    let mut s = Stage::new(Router::Kind, true);
    let k = s.enter(s.code(), Router::Strict);
    s.run(3.0);
    s.talk(k);
    assert_eq!((s.host.1.ways(), s.guests[k].1.ways()), ((0, 1), (0, 1)));
    assert!(s.desk.0.passed > 50_000);
}
#[test]
fn a_straight_way_may_break() {
    let mut s = Stage::new(Router::Kind, true);
    let k = s.enter(s.code(), Router::Kind);
    s.run(3.0);
    assert_eq!(s.guests[k].1.ways(), (1, 0));
    s.homes[1].router.set(Router::Strict);
    s.run(4.0);
    assert_eq!((s.host.1.ways(), s.guests[k].1.ways()), ((0, 1), (0, 1)));
    s.talk(k);
    s.homes[1].router.set(Router::Kind);
    s.run(16.0);
    assert_eq!(s.guests[k].1.ways(), (1, 0));
    // Die Verbindung darüber hat nichts gemerkt
    assert!(!s.host.0.news.iter().any(|n| matches!(n, News::Lost { .. })));
}
#[test]
fn who_hides_their_address_is_not_introduced() {
    let mut s = Stage::new(Router::Kind, false);
    let k = s.enter(s.code(), Router::Kind);
    s.run(3.0);
    s.talk(k);
    assert_eq!(s.guests[k].1.ways(), (0, 1));
    assert!(!s.homes[1].open.borrow().contains(&addr(1)));
}
#[test]
fn wrong_codes_and_a_missing_relay_are_named() {
    let mut s = Stage::new(Router::Kind, true);
    let code = s.code();
    let all = [Code { secret: code.secret ^ 1, ..code }, Code { room: code.room ^ 1, ..code }];
    for c in all {
        s.enter(c, Router::Kind);
    }
    s.run(2.0);
    for (g, _) in &s.guests {
        assert_eq!(g.phase, Phase::Over("there is no room with this code".into()));
    }
    s.air.set(RELAY, Quality { loss: 1.0, ..Default::default() });
    let k = s.enter(code, Router::Kind);
    s.run(9.0);
    assert_eq!(s.guests[k].0.phase, Phase::Over("the relay does not answer".into()));
    s.run(15.0);
    assert_eq!((s.host.1.code(), s.host.1.fault()), (None, Some("the relay does not answer")));
}
#[test]
fn a_new_address_behind_the_router_and_a_new_relay_cost_nothing() {
    let mut s = Stage::new(Router::Strict, true);
    let k = s.enter(s.code(), Router::Strict);
    s.run(2.0);
    *s.homes[1].wire.borrow_mut() = s.air.wire(addr(77));
    s.run(6.0);
    s.talk(k);
    let code = s.code();
    s.desk.0 = Relay::new(Limits::default());
    s.run(7.0);
    s.talk(k);
    assert_eq!(s.code(), code);
    assert!(!s.host.0.news.iter().any(|n| matches!(n, News::Lost { .. })));
}
#[test]
fn the_room_stays_when_the_host_leaves() {
    // Einmal verabschiedet er sich, einmal ist er einfach weg
    for polite in [true, false] {
        let mut s = Stage::new(Router::Kind, true);
        let code = s.code();
        let (a, b) = (s.enter(code, Router::Strict), s.enter(code, Router::Strict));
        s.run(3.0);
        let (heir, seat, pair) = (s.seat(a), s.seat(b), Pair::new());
        let all: Vec<_> = s.host.0.guests().collect();
        let of = |k| *all.iter().find(|g| g.0 == k).unwrap();
        let key = pair.public;
        s.guests[b].0.wish.heir = Some((of(heir).2, key));
        s.guests[a].0.peers = vec![of(seat).2];
        if polite {
            let (h, l) = &mut s.host;
            h.close(LEFT, l, s.now);
            s.run(0.5);
            assert_eq!(s.guests[a].0.phase, Phase::Over(LEFT.into()));
        } else {
            s.air.set(addr(1), Quality { loss: 1.0, ..Default::default() });
            s.run(15.0);
            assert!(s.guests[a].0.called);
        }
        let mut h = Host::new(rules(pair));
        h.reserve(seat, "Bo", handed(&of(seat).1, &key), s.now);
        h.expected = vec![of(seat).2];
        let mut line = s.guests.remove(0).1;
        line.lead();
        s.host = (h, line);
        s.run(8.0);
        assert_eq!(s.seat(0), seat);
        assert!(s.host.0.news.contains(&News::Joined { seat, again: true }));
        // Der Code von vorhin gilt noch
        assert_eq!(s.code(), code);
        let new = s.guests.len();
        let home = Stage::home(&s.air, 60, Router::Strict);
        let line = Bridge::enter(Box::new(home), RELAY, code, true);
        let wish = Wish { to: HOST, key: None, known: vec![], heir: None, ..s.guests[0].0.wish.clone() };
        s.guests.push((Guest::new(wish, s.now), line));
        s.run(3.0);
        s.seat(new);
        s.talk(new);
    }
}
