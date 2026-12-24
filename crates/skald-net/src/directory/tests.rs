use super::*;
use crate::{
    door::{Guest, Host, Phase, Rules, Wish, password},
    line::{Air, Dice, Quality},
    secret::Pair,
};
fn at(n: u8) -> SocketAddr {
    SocketAddr::from(([10, 0, 0, n], 1000))
}
#[test]
fn games_are_listed_found_and_joined() {
    let air = Air::new(3, Quality { loss: 0.1, delay: 40_000, ..Default::default() });
    let (mut d, mut dw) = (Directory::default(), air.wire(at(1)));
    let pair = Pair::new();
    let info = Info { name: "Friday".into(), key: pair.public, most: 4, ..Default::default() };
    let mut h = Host::new(Rules {
        game: 7,
        version: 1,
        players: 4,
        watchers: 0..0,
        per_address: 0,
        password: password(""),
        tokens: None,
        rate: 1e5,
        grace: SEC,
        pair,
    });
    (h.info, h.listing) = (Some(info.clone()), Some(Listing::new(at(1))));
    let mut hw = air.wire(at(2));
    let (mut seeker, mut cookie, mut found, mut guest) = (air.wire(at(3)), [0; 16], None, None);
    let mut gw = air.wire(at(4));
    for f in 0..1500u64 {
        let now = f * 16_667;
        air.advance(now);
        d.pump(&mut dw, now);
        h.pump(&mut hw, now);
        h.flush(&mut hw, now);
        if f % 30 == 0 && found.is_none() {
            seeker.send(at(1), &seek(5, &cookie, 7));
        }
        let mut b = [0; 2048];
        while let Some((n, _)) = seeker.recv(&mut b) {
            match answer(&b[..n], 5).unwrap() {
                Answer::Cookie(c) => cookie = c,
                Answer::Games(g) => found = g.into_iter().next().or(found),
            }
        }
        if let Some((to, i)) = &found {
            assert_eq!((*to, i), (at(2), &info));
            let wish = Wish {
                to: *to,
                key: Some(i.key),
                password: password(""),
                game: 7,
                version: 1,
                name: "Ada".into(),
                token: String::new(),
                rate: 1e5,
                grace: SEC,
                meet: Some(at(1)),
                watch: false,
                known: vec![],
                heir: None,
                own: None,
                room: None,
            };
            let g: &mut Guest = guest.get_or_insert_with(|| Guest::new(wish, now));
            g.pump(&mut gw, now);
            g.flush(&mut gw, now);
        }
    }
    assert!(matches!(guest.unwrap().phase, Phase::In(0)));
    h.close("done", &mut hw, 1500 * 16_667);
    for f in 1500..4000u64 {
        air.advance(f * 16_667);
        d.pump(&mut dw, f * 16_667);
    }
    assert!(d.is_empty());
}
#[test]
fn strangers_cannot_fill_or_use_it() {
    let air = Air::new(3, Quality::default());
    let (mut d, mut w, mut dice) = (Directory::default(), air.wire(at(1)), Dice(5));
    let good = question(ENTER, 5, &[0; 16], |w| {
        w.long(7);
        Info::default().write(w);
    });
    for n in 0..20_000u64 {
        let mut p = good.clone();
        for _ in 0..dice.below(6) {
            let k = dice.below(120) as usize;
            p[k] = dice.next() as u8;
        }
        let _ = d.take(&p, SocketAddr::from((Ipv4Addr::from_bits(n as u32), 5)), &mut w, n);
        let _ = answer(&p, 5);
    }
    assert!(d.is_empty());
    let (n, bytes) = air.count();
    assert!(bytes < n.max(1) * 60, "{bytes} bytes in {n} answers");
}
#[test]
fn a_list_for_one_game_takes_no_other() {
    let air = Air::new(3, Quality::default());
    let (mut d, mut w) = (Directory { only: vec![7], ..Default::default() }, air.wire(at(1)));
    for game in [7, 8] {
        let from = at(game as u8);
        let q = question(ENTER, 5, &d.cookie(from, 0), |w| {
            w.long(game);
            Info::default().write(w);
        });
        d.take(&q, from, &mut w, 0).unwrap();
    }
    assert_eq!(d.games().map(|g| (g.0, g.1)).collect::<Vec<_>>(), [(at(7), 7)]);
}
/// Wer nur die Adresse des Verzeichnisses fälscht, kann einen Server zu nichts bewegen
#[test]
fn a_false_directory_is_not_heard() {
    let (mut l, a) = (Listing::new(at(1)), at(9));
    let come = |nonce: u64| {
        let mut w = head(COME, nonce);
        write_addr(&mut w, a);
        w.done()
    };
    assert_eq!(l.take(&come(0)), None);
    let mut w = head(COOKIE, l.nonce ^ 1);
    w.bytes(&[3; 16]);
    assert!(l.take(&w.done()).is_none() && l.cookie == [0; 16]);
    let right = come(l.nonce);
    assert_eq!(l.take(&right), Some(a));
}
