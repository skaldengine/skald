//! Wer an der Tür wartet, darf wenig kosten, und wer umsonst kam, darf es noch einmal versuchen.
use super::*;
use crate::{conn::Conn, secret::begin};

/// Jemand, der nur die Schlüssel getauscht hat und noch nicht sagte, wer er ist
fn shake(s: &mut Stage, from: SocketAddr) -> (Conn, Wire) {
    let mut n = begin(&7u64.to_le_bytes(), &[0; 32], None).unwrap();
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
    let public = s.host.0.rules.pair.public;
    n.set_psk(2, &password("elk").key(&public)).unwrap();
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
