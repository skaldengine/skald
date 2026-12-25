//! Leute, die ein Server an ihrem Schlüssel erkennt.
use super::*;

fn known(name: &str, own: u8) -> Wish {
    Wish { own: Some([own; 32]), ..wish(name) }
}
fn stage(wishes: Vec<Wish>) -> Stage {
    let mut s = Stage::new(rules(4), wishes, Quality { delay: 30 * MS, ..Default::default() });
    s.host.0.folk = Some(Folk::default());
    s
}
#[test]
fn a_player_is_known_by_a_number_that_differs_on_every_server() {
    let mut s = stage(vec![known("a", 1), known("b", 2), wish("nobody")]);
    s.run(2.0);
    let public = s.host.0.rules.pair.public;
    let seats: Vec<usize> = (0..2)
        .map(|k| match s.guests[k].0.phase {
            Phase::In(seat) => seat,
            ref p => panic!("{p:?}"),
        })
        .collect();
    assert_eq!(s.host.0.who(seats[0]), Some(person(&[1; 32], &public)));
    assert_eq!(s.guests[1].0.who(), s.host.0.who(seats[1]));
    assert_ne!(person(&[1; 32], &public), person(&[1; 32], &Pair::new().public));
    assert_ne!(own_of(&[1; 32], 1), own_of(&[1; 32], 2));
    assert!(s.over(2).contains("needs the key"), "{}", s.over(2));
}
#[test]
fn who_comes_from_another_computer_takes_the_seat_along() {
    let mut s = stage(vec![known("a", 1)]);
    s.run(1.0);
    s.guests.push((Guest::new(known("a", 1), s.now), s.air.wire(addr(9))));
    s.run(2.0);
    assert!(s.over(0).contains("somewhere else"), "{}", s.over(0));
    assert_eq!(s.guests[1].0.phase, Phase::In(0));
    assert_eq!(s.host.0.taken().count(), 1);
}
#[test]
fn barred_and_new_people_stay_outside_and_a_ban_ends() {
    let mut s = stage(vec![known("a", 1), known("b", 2), known("c", 3)]);
    let public = s.host.0.rules.pair.public;
    let who = |n: u8| person(&[n; 32], &public);
    let f = s.host.0.folk.as_mut().unwrap();
    f.know(who(1));
    f.know(who(2));
    f.shut = true;
    f.bar(who(1), &[], Bar { until: 0, why: "cheating".into() });
    f.bar(who(2), &[], Bar { until: today() - 1, why: String::new() });
    s.run(2.0);
    assert!(s.over(0).ends_with("let you in: cheating"), "{}", s.over(0));
    assert_eq!(s.guests[1].0.phase, Phase::In(0));
    assert!(s.over(2).contains("locked"), "{}", s.over(2));
    // Von demselben Anschluss kommt er auch mit einem neuen Schlüssel nicht herein
    let house = house(addr(20).ip(), &s.host.0.rules.pair.private);
    let f = s.host.0.folk.as_mut().unwrap();
    f.shut = false;
    f.bar(who(1), &[house], Bar::default());
    f.bar(who(3), &[house], Bar::default());
    f.pardon(&who(3));
    s.guests = vec![(Guest::new(known("d", 4), s.now), s.air.wire(addr(20)))];
    s.run(2.0);
    assert!(s.over(0).contains("does not let you in"), "{}", s.over(0));
    s.host.0.folk.as_mut().unwrap().pardon(&who(1));
    // Erst weg mit der alten Leitung: Sie nähme die neue unter derselben Adresse mit
    s.guests.clear();
    s.guests = vec![(Guest::new(known("d", 4), s.now), s.air.wire(addr(20)))];
    s.run(2.0);
    assert!(matches!(s.guests[0].0.phase, Phase::In(_)));
}
#[test]
fn a_server_that_restarts_with_its_key_is_found_again() {
    let mut s = stage(vec![known("a", 1)]);
    s.run(1.0);
    let pair = s.host.0.rules.pair.clone();
    let (h, w) = &mut s.host;
    h.close(RESTART, w, s.now);
    s.run(0.04);
    assert_eq!(s.guests[0].0.phase, Phase::Knocking);
    let mut h = Host::new(Rules { pair, ..rules(4) });
    h.folk = Some(Folk::default());
    s.host.0 = h;
    s.run(3.0);
    assert_eq!(s.guests[0].0.phase, Phase::In(0));
    assert!(s.guests[0].0.news.contains(&News::Joined { seat: 0, again: false }));
}
