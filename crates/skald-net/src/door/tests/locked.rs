use super::*;
use crate::secret::from_password;

fn come(password: Password, key: Option<[u8; 32]>, at: u8, s: &mut Stage) -> Phase {
    let w = Wish { password, key, ..wish("Ada") };
    s.guests = vec![(Guest::new(w, s.now), s.air.wire(addr(at)))];
    s.run(2.0);
    s.guests[0].0.phase.clone()
}
#[test]
fn a_password_makes_another_key_for_every_server() {
    let p = password("elk");
    let known = [
        0xfa, 0x57, 0x36, 0x82, 0x1d, 0x1d, 0xc4, 0x62, 0x3e, 0x84, 0x12, 0xfc, 0x23, 0xc1, 0x58, 0x41, 0x76, 0x1b,
        0x19, 0xe2, 0xc8, 0xf7, 0x77, 0xe0, 0x10, 0xcd, 0x11, 0x7d, 0xdc, 0xa5, 0xe3, 0x7f,
    ];
    assert_eq!(from_password("elk", &[7; 32]), known);
    assert_eq!((p.key(&[7; 32]), p.clone().key(&[7; 32])), (known, known));
    assert_ne!(p.key(&[8; 32]), known);
    assert_ne!(password("moose").key(&[7; 32]), known);
    assert!(password("").is_empty() && password("").key(&[7; 32]) == [0; 32] && !p.is_empty());
}
#[test]
fn only_the_right_password_opens_with_and_without_the_key_of_the_server() {
    let mut s = Stage::new(rules(4), vec![], Quality::default());
    let public = s.host.0.rules.pair.public;
    let wrong = Phase::Over("the password is wrong".into());
    assert_eq!(come(password("elk"), None, 2, &mut s), Phase::In(0));
    assert_eq!(come(password("elk"), Some(public), 3, &mut s), Phase::In(1));
    assert_eq!(come(password("moose"), None, 4, &mut s), wrong);
    assert_eq!(come(password(""), Some(public), 5, &mut s), wrong);
    let mut open = Stage::new(Rules { password: password(""), ..rules(4) }, vec![], Quality::default());
    assert_eq!(come(password(""), None, 2, &mut open), Phase::In(0));
    assert_eq!(come(password("elk"), None, 3, &mut open), wrong);
}
#[test]
fn programs_of_another_age_say_which_side_has_to_be_updated() {
    let air = Air::new(1, Quality::default());
    let (mut h, mut w, mut old) = (Host::new(rules(4)), air.wire(addr(1)), air.wire(addr(2)));
    let k = greet::Knock { version: greet::VERSION, game: 7, nonce: 5, cookie: [0; 16], noise: vec![1; 48] };
    let mut p = greet::knock(&k);
    assert_eq!(p[5], greet::VERSION);
    p[5] -= 1;
    h.take(&p, addr(2), &mut w, 0);
    air.advance(1);
    let mut b = [0; 2048];
    let (n, _) = old.recv(&mut b).unwrap();
    let (kind, _, nonce, mut r) = greet::read_head(&b[..n]).unwrap();
    assert_eq!((kind, nonce, r.get(8)), (greet::REFUSE, 5, Ok(greet::No::Version as u32)));
    for (theirs, says) in [(greet::VERSION - 1, "has to be updated"), (greet::VERSION + 1, "update this game")] {
        let (mut g, mut line) = (Guest::new(wish("Ada"), 0), air.wire(addr(3)));
        g.flush(&mut line, 0);
        air.advance(2);
        let (n, _) = std::iter::from_fn(|| w.recv(&mut b)).last().unwrap();
        let mut no = greet::head(greet::REFUSE, greet::read_head(&b[..n]).unwrap().2);
        no.put(greet::No::Version as u32, 8);
        let mut no = no.done();
        no[5] = theirs;
        g.take(&no, addr(1), 2);
        assert!(matches!(&g.phase, Phase::Over(why) if why.contains(says)), "{:?}", g.phase);
    }
}
