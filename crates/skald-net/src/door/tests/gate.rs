//! Wer an der Tür wartet, darf wenig kosten, und wer umsonst kam, darf es noch einmal versuchen.
use super::*;
use crate::{conn::Conn, secret::begin};

/// Jemand, der nur die Schlüssel getauscht hat und noch nicht sagte, wer er ist
fn shake(s: &mut Stage, from: SocketAddr) -> (Conn, Wire) {
    let mut n = begin(&7u64.to_le_bytes(), &password("elk"), None).unwrap();
    let mut b = [0; 2048];
    let len = n.write_message(&[], &mut b).unwrap();
    let (noise, mut line) = (b[..len].to_vec(), s.air.wire(from));
    let (mut cookie, mut reply) = ([0; 16], vec![]);
    for _ in 0..2 {
        let k = greet::Knock { version: greet::VERSION, game: 7, nonce: 1, cookie, noise: noise.clone() };
        let (h, w) = &mut s.host;
        h.take(&greet::knock(&k), from, w, s.now);
        s.now += 200;
        s.air.advance(s.now);
        let len = line.recv(&mut b).unwrap().0;
        let mut r = greet::read_head(&b[..len]).unwrap().3;
        if b[0] == greet::COOKIE {
            cookie = r.bytes(16).unwrap().try_into().unwrap();
        } else {
            reply = r.blob(300).unwrap();
        }
    }
    n.read_message(&reply, &mut b).unwrap();
    (Conn::new(n.into_stateless_transport_mode().unwrap(), s.now, 1e6), line)
}
#[test]
fn whoever_talks_without_a_greeting_has_to_go() {
    let mut s = Stage::new(rules(4), vec![], Quality::default());
    let (mut c, mut line) = shake(&mut s, addr(9));
    assert_eq!(s.host.0.pending.len(), 1);
    for k in 0..600 {
        s.now += MS;
        // Karten und Briefe, nur nie den Gruß
        c.card(None, vec![7; 900]);
        c.write(BULK, &[k as u8; 40]);
        c.flush(&mut line, addr(1), s.now);
        s.air.advance(s.now);
        s.host.0.pump(&mut s.host.1, s.now);
    }
    assert!(s.host.0.pending.is_empty() && s.host.0.news.is_empty());
}
#[test]
fn a_full_server_does_not_use_up_a_token() {
    let key = crate::secret::from_text("t", "k");
    let once = Wish { token: stamp(&key, "Ada", "", u64::MAX), ..wish("") };
    let mut s = Stage::new(Rules { tokens: Some(key), ..rules(1) }, vec![once.clone()], Quality::default());
    assert_eq!(s.host.0.sit("me"), Some(0));
    s.run(1.0);
    assert_eq!(s.over(0), "the game is full");
    s.host.0.kick(0, "stood up", &mut s.host.1, s.now);
    s.guests[0].0 = Guest::new(once, s.now);
    s.run(1.0);
    assert_eq!(s.guests[0].0.phase, Phase::In(0));
}
#[test]
fn a_guest_reads_which_package_differs() {
    let of = |all: &[(&str, &str, u64)]| all.iter().map(|p| Pack::new(p.0, p.1, [p.2, 0])).collect::<Vec<_>>();
    let there = of(&[("lamps", "1.1.0", 1), ("moths", "2.0.0", 2)]);
    let long = "l".repeat(60);
    let cut = format!("the package '{}' is 1000.1000.1000 here and missing on the server", &long[..48]);
    let help = "copy the game with its packages from one side to the other";
    for (here, says) in [
        (
            of(&[("lamps", "1.0.0", 1), ("moths", "2.0.0", 2)]),
            "the package 'lamps' is 1.0.0 here and 1.1.0 on the server",
        ),
        (
            of(&[("lamps", "1.1.0", 1), ("moths", "2.0.0", 3)]),
            "the package 'moths' is 2.0.0 here and on the server, but with other files",
        ),
        (of(&[("lamps", "1.1.0", 1)]), "the package 'moths' is missing here and 2.0.0 on the server"),
        (
            of(&[("lamps", "1.1.0", 1), ("moths", "2.0.0", 2), ("owls", "3.0.0", 3)]),
            "the package 'owls' is 3.0.0 here and missing on the server",
        ),
        (of(&[(long.as_str(), "1000.1000.1000", 1), ("lamps", "1.1.0", 1), ("moths", "2.0.0", 2)]), cut.as_str()),
    ] {
        let wish = Wish { version: 4, packs: here, ..wish("Ada") };
        let mut s = Stage::new(Rules { packs: there.clone(), ..rules(4) }, vec![wish], Quality::default());
        s.run(1.0);
        assert_eq!(s.over(0), format!("{says}: {help}"));
    }
    let same = Wish { version: 4, packs: there.clone(), ..wish("Ada") };
    let mut s = Stage::new(Rules { packs: there, ..rules(4) }, vec![same], Quality::default());
    s.run(1.0);
    assert_eq!(s.over(0), "the files of the game differ: both sides need the same version");
}
#[test]
fn example_scenes_count_only_where_both_have_them() {
    for (scenes, fine) in [(0, true), (5, true), (6, false)] {
        let of = |scenes| vec![Pack::new("lamps", "1.0.0", [1, scenes])];
        let guest = Wish { packs: of(scenes), ..wish("Ada") };
        let mut s = Stage::new(Rules { packs: of(5), ..rules(4) }, vec![guest], Quality::default());
        s.run(1.0);
        assert_eq!(s.guests[0].0.phase == Phase::In(0), fine, "{:?}", s.guests[0].0.phase);
    }
}
#[test]
fn many_packages_and_a_long_token_fit_into_the_greeting() {
    let key = crate::secret::from_text("t", "k");
    let packs: Vec<Pack> = (0..60).map(|k| Pack::new(&format!("{k:060}"), "1000.1000.1000", [k, k])).collect();
    let token = stamp(&key, "Ada", &"n".repeat(120), u64::MAX);
    assert!(token.len() <= 600, "{}", token.len());
    let guest = Wish { token, packs: packs.clone(), own: Some([1; 32]), ..wish("Ada") };
    let mut s = Stage::new(Rules { tokens: Some(key), packs, ..rules(2) }, vec![guest], Quality::default());
    s.run(2.0);
    assert_eq!(s.guests[0].0.phase, Phase::In(0));
}
