//! Der Vermittler für sich: was Fremde und Übermütige bei ihm erreichen.
use super::*;
use crate::relay::post::{self, No, Reply, Sit};

/// Jemand, der die Pakete selbst schreibt
struct Someone {
    wire: Wire,
    cookie: [u8; 16],
}
fn sit(me: u64, lead: bool) -> Sit {
    Sit { room: 5, gate: [1; 16], me, lead, direct: true, near: None, was: None }
}
struct Desk {
    air: Air,
    relay: Relay,
    wire: Wire,
    now: Time,
}
impl Desk {
    fn new(limits: Limits) -> Self {
        let air = Air::new(1, Quality::default());
        let wire = air.wire(RELAY);
        Self { air, relay: Relay::new(limits), wire, now: SEC }
    }
    fn someone(&self, at: SocketAddr) -> Someone {
        Someone { wire: self.air.wire(at), cookie: [0; 16] }
    }
    fn turn(&mut self) {
        self.air.advance(self.now);
        self.relay.pump(&mut self.wire, self.now);
        self.air.advance(self.now);
    }
    fn wait(&mut self, secs: u64) {
        for _ in 0..secs {
            self.now += SEC;
            self.turn();
        }
    }
    fn ask(&mut self, s: &mut Someone, q: Sit) -> Reply {
        for _ in 0..2 {
            s.wire.send(RELAY, &post::sit(3, &s.cookie, &q));
            self.turn();
            let r = s.replies().pop().expect("an answer");
            match r {
                Reply::Cookie(c) => s.cookie = c,
                r => return r,
            }
        }
        panic!("the cookie is not accepted")
    }
    fn chair(&mut self, s: &mut Someone, q: Sit) -> Chair {
        match self.ask(s, q) {
            Reply::Sat { own, .. } => own,
            r => panic!("{r:?}"),
        }
    }
}
impl Someone {
    fn mail(&mut self) -> Vec<Vec<u8>> {
        let mut b = [0; 2048];
        std::iter::from_fn(|| self.wire.recv(&mut b).map(|(n, _)| b[..n].to_vec())).collect()
    }
    fn replies(&mut self) -> Vec<Reply> {
        let one = |b: Vec<u8>| {
            let (kind, _, nonce, mut r) = crate::door::greet::read_head(&b).ok()?;
            assert_eq!(nonce, 3);
            Reply::read(kind, &mut r).ok()
        };
        self.mail().into_iter().filter_map(one).collect()
    }
    fn pass(&mut self, to: Chair, data: &[u8]) {
        let mut b = [&[0; post::WRAP][..], data].concat();
        post::label(&mut b, to);
        self.wire.send(RELAY, &b);
    }
}
fn far(a: u8, b: u8) -> SocketAddr {
    SocketAddr::from(([11, 0, a, b], 1000))
}
#[test]
fn packets_reach_only_those_in_the_same_room() {
    let mut d = Desk::new(Limits::default());
    let (mut a, mut b, mut c) = (d.someone(far(0, 1)), d.someone(far(0, 2)), d.someone(far(0, 3)));
    let (ca, cb) = (d.chair(&mut a, sit(1, true)), d.chair(&mut b, sit(2, false)));
    let cc = d.chair(&mut c, Sit { room: 6, ..sit(3, true) });
    assert!(ca.house != cb.house && ca.number != cb.number);
    a.pass(cb, b"hi");
    // In einem anderen Raum, und einer, den es nicht gibt
    a.pass(Chair { house: 9, ..cc }, b"no");
    a.pass(Chair { house: 0, number: 999 }, b"no");
    // Wer nirgends sitzt, wird nur gefragt, wer er ist
    let mut x = d.someone(far(0, 9));
    x.pass(ca, b"no");
    d.turn();
    let mut want = [&[0; post::WRAP][..], b"hi"].concat();
    post::label(&mut want, ca);
    assert_eq!((b.mail(), a.mail(), c.mail(), x.mail()), (vec![want], vec![], vec![], vec![vec![post::WHO]]));
}
#[test]
fn the_same_house_has_the_same_address() {
    let mut d = Desk::new(Limits::default());
    let all: Vec<_> = (0..3u8)
        .map(|k| {
            let mut s = d.someone(SocketAddr::from(([11, 0, 0, 1 + k / 2], 1000 + k as u16)));
            d.chair(&mut s, sit(k as u64, k == 0)).addr()
        })
        .collect();
    assert!(all[0].ip() == all[1].ip() && all[0] != all[1] && all[0].ip() != all[2].ip());
    assert!(all.iter().all(|a| is_inside(*a) && Chair::of(*a).is_some_and(|c| c.addr() == *a)));
    assert!(is_inside(HOST) && Chair::of(HOST).is_none() && !is_inside(RELAY));
}
#[test]
fn nobody_takes_more_than_their_share() {
    let mut d = Desk::new(Limits { rooms: 9, seats: 3, each: 9, ..Default::default() });
    let mut s: Vec<_> = (0..12).map(|k| d.someone(far(1, k))).collect();
    d.chair(&mut s[0], sit(0, true));
    // Zwei weitere passen hinein
    for (k, full) in [(1, false), (2, false), (3, true)] {
        let r = d.ask(&mut s[k], sit(k as u64, false));
        assert_eq!(r == Reply::No(No::Full), full, "{r:?}");
    }
    // Mit derselben Nummer und einem anderen Geheimnis
    let other = |me, lead| Sit { gate: [2; 16], ..sit(me, lead) };
    assert_eq!(d.ask(&mut s[4], other(4, true)), Reply::No(No::Taken));
    assert_eq!(d.ask(&mut s[4], other(4, false)), Reply::No(No::Unknown));
    // Acht Räume für eine Adresse, neun insgesamt
    let open = |d: &mut Desk, at, room| {
        let mut s = d.someone(at);
        d.ask(&mut s, Sit { room, ..sit(100 + room as u64, true) })
    };
    let one = |n: u32| SocketAddr::from(([12, 0, 0, 1], n as u16));
    assert!((10..18).all(|n| matches!(open(&mut d, one(n), n), Reply::Sat { .. })));
    d.now += SEC;
    assert_eq!(open(&mut d, one(18), 18), Reply::No(No::Busy));
    assert_eq!(d.relay.count(), (9, 11));
}
#[test]
fn a_room_carries_only_so_much() {
    let mut d = Desk::new(Limits { room_rate: 100_000.0, ..Default::default() });
    let (mut a, mut b) = (d.someone(far(0, 1)), d.someone(far(0, 2)));
    let (_, cb) = (d.chair(&mut a, sit(1, true)), d.chair(&mut b, sit(2, false)));
    d.wait(1);
    b.mail();
    (0..200).for_each(|_| a.pass(cb, &[7; 1000]));
    d.turn();
    let n = b.mail().len();
    assert!((45..=50).contains(&n) && d.relay.dropped > 150_000, "{n}");
}
#[test]
fn many_busy_rooms_of_one_leave_room_for_others() {
    let mut d = Desk::new(Limits { room_rate: 100_000.0, rate: 400_000.0, ..Default::default() });
    let room = |k: u32, me, lead| Sit { room: 20 + k, ..sit(me, lead) };
    let mut busy = vec![];
    for k in 0..8u32 {
        let mut s = d.someone(SocketAddr::from(([12, 0, 0, 1], 2000 + k as u16)));
        d.chair(&mut s, room(k, 1, true));
        let mut t = d.someone(far(2, k as u8));
        let to = d.chair(&mut t, room(k, 2, false));
        busy.push((s, t, to));
    }
    let (mut a, mut b) = (d.someone(far(3, 1)), d.someone(far(3, 2)));
    let (_, to) = (d.chair(&mut a, room(9, 1, true)), d.chair(&mut b, room(9, 2, false)));
    b.mail();
    let mut got = 0;
    for _ in 0..200 {
        d.now += SEC / 50;
        for (s, _, to) in &mut busy {
            (0..3).for_each(|_| s.pass(*to, &[7; 1000]));
        }
        a.pass(to, &[7; 500]);
        d.turn();
        got += b.mail().len();
    }
    assert_eq!(got, 200);
    assert!(d.relay.dropped > 1_000_000, "{}", d.relay.dropped);
}
#[test]
fn only_two_who_want_it_are_introduced() {
    let mut d = Desk::new(Limits::default());
    let (mut a, mut b) = (d.someone(far(0, 1)), d.someone(far(0, 2)));
    let near = Some(far(9, 9));
    let (ca, cb) = (d.chair(&mut a, Sit { near, ..sit(1, true) }), d.chair(&mut b, Sit { near, ..sit(2, false) }));
    a.wire.send(RELAY, &post::meet(3, cb));
    d.turn();
    assert!(a.mail().is_empty() && b.mail().is_empty());
    b.wire.send(RELAY, &post::meet(3, ca));
    d.turn();
    let (ra, rb) = (a.replies().pop().unwrap(), b.replies().pop().unwrap());
    let (Reply::Peer { who, at, near: None, key }, Reply::Peer { key: same, .. }) = (ra, rb) else { panic!() };
    // Aus verschiedenen Häusern: Die Adresse im Haus nützt niemandem und bleibt geheim
    assert_eq!((who, at, key), (cb, far(0, 2), same));
}
#[test]
fn leaving_needs_the_own_number_and_empty_rooms_vanish() {
    let mut d = Desk::new(Limits::default());
    let (mut a, mut b) = (d.someone(far(0, 1)), d.someone(far(0, 2)));
    let (ca, cb) = (d.chair(&mut a, sit(1, true)), d.chair(&mut b, sit(2, false)));
    a.wire.send(RELAY, &post::gone(3, 7));
    d.turn();
    assert_eq!(d.relay.count(), (1, 2));
    a.wire.send(RELAY, &post::gone(3, 1));
    d.turn();
    assert_eq!(d.relay.count(), (1, 1));
    assert_eq!(d.ask(&mut b, sit(2, false)), Reply::Sat { own: cb, host: None });
    // Wer nach ihm kommt, wird der Gastgeber
    assert_eq!(d.ask(&mut b, sit(2, true)), Reply::Sat { own: cb, host: Some(cb) });
    // Der Erste kommt zurück und ist es nicht mehr
    let back = Sit { was: Some(ca), ..sit(1, true) };
    assert_eq!(d.ask(&mut a, back), Reply::Sat { own: ca, host: Some(cb) });
    d.wait(40);
    assert_eq!(d.relay.count(), (1, 0));
    d.wait(130);
    assert_eq!(d.relay.count(), (0, 0));
}
