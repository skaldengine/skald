//! Zusehen, nach einem Neustart zurückkommen, und umziehen, wenn der Server geht.
use super::*;
use crate::secret::handed;

#[test]
fn watchers_have_seats_of_their_own() {
    let r = Rules { watchers: 2..3, ..rules(1) };
    let watch = |n| Wish { watch: true, ..wish(n) };
    let mut s = Stage::new(r, vec![wish("Ada"), watch("Bo"), watch("Cy")], Quality::default());
    s.run(3.0);
    assert_eq!(s.guests[0].0.phase, Phase::In(0));
    let seats: Vec<_> = s.guests[1..].iter().filter(|g| g.0.phase == Phase::In(2)).collect();
    assert_eq!(seats.len(), 1);
    assert!(s.guests[1..].iter().any(|g| g.0.phase == Phase::Over("the game is full".into())));
    assert!(!s.host.0.sit_at(2, "bot", true));
    let mut s = Stage::new(rules(4), vec![watch("Ada")], Quality::default());
    s.run(3.0);
    assert_eq!(s.over(0), "this server lets nobody watch");
}
#[test]
fn a_new_program_finds_its_old_seat() {
    let mut s = Stage::new(rules(3), vec![wish("Ada"), wish("Bo")], Quality::default());
    s.run(1.0);
    let Phase::In(seat) = s.guests[0].0.phase else { panic!() };
    let known = vec![([1; 32], [2; 16]), s.guests[0].0.memory().unwrap()];
    // Ohne Abschied beendet
    s.guests[0].0 = Guest::new(Wish { known, ..wish("Ada") }, s.now);
    s.run(1.0);
    assert_eq!(s.guests[0].0.phase, Phase::In(seat));
    assert!(s.host.0.news.contains(&News::Joined { seat, again: true }));
}
#[test]
fn what_a_successor_is_told_opens_no_seat_at_the_server() {
    let mut s = Stage::new(rules(3), vec![wish("Ada"), wish("Bo")], Quality::default());
    s.run(1.0);
    let (Phase::In(ada), Phase::In(bo)) = (s.guests[0].0.phase.clone(), s.guests[1].0.phase.clone()) else { panic!() };
    let (key, secret) = s.guests[1].0.memory().unwrap();
    let known = vec![(key, handed(&secret, &Pair::new().public))];
    s.guests[0].0 = Guest::new(Wish { known, ..wish("Ada") }, s.now);
    s.run(1.0);
    let Phase::In(new) = s.guests[0].0.phase else { panic!() };
    assert!(new != ada && new != bo);
    assert_eq!(s.guests[1].0.phase, Phase::In(bo));
}
#[test]
fn when_the_host_leaves_the_heir_goes_on() {
    let q = Quality { delay: 40 * MS, ..Default::default() };
    // Einmal verabschiedet er sich, einmal ist er einfach weg
    for polite in [true, false] {
        let mut s = Stage::new(rules(3), vec![wish("Ada"), wish("Bo")], q);
        s.run(2.0);
        let Phase::In(seat) = s.guests[1].0.phase else { panic!() };
        let pair = Pair::new();
        let secret = handed(&s.host.0.guests().find(|g| g.0 == seat).unwrap().1, &pair.public);
        s.guests[1].0.wish.heir = Some((addr(2), pair.public));
        s.guests[0].0.peers = vec![addr(3)];
        if polite {
            let (h, w) = &mut s.host;
            h.close(LEFT, w, s.now);
            s.run(0.5);
            assert_eq!(s.over(0), LEFT);
        } else {
            s.air.set(addr(1), Quality { loss: 1.0, ..Default::default() });
            s.run(15.0);
            assert!(s.guests[0].0.called);
        }
        let mut h = Host::new(Rules { pair, ..rules(3) });
        h.reserve(seat, "Bo", secret, s.now);
        h.expected = vec![addr(3)];
        s.host = (h, s.guests.remove(0).1);
        s.run(4.0);
        assert_eq!(s.guests[0].0.phase, Phase::In(seat));
        assert!(s.host.0.news.contains(&News::Joined { seat, again: true }));
        assert_eq!(s.host.0.name(seat), Some("Bo"));
    }
}
