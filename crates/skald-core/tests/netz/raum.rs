//! Zusammen in einem Raum bei einem Vermittler: Code statt Adresse, und der Gastgeber darf gehen.
use super::{
    erbe::{begin_with, leader, same, world},
    opts, run, say,
};
use skald_core::net::{HostOpts, JoinOpts, PartyOpts};
use skald_net::line::Quality;

const ALL: &str = "return table.concat(log, ', ')";

fn through_a_relay(players: usize) -> PartyOpts {
    PartyOpts { relay: true, ..opts(players, 0.02, 40, true) }
}
#[test]
fn a_room_goes_on_without_its_host() {
    let a = world("netz_raum");
    let mut p = begin_with(&a, &through_a_relay(3));
    let code = say(&mut p.host, "return net.room");
    assert!(code.ends_with("@10.0.0.2:7459") && code.len() == 14 + 14, "{code}");
    for g in &mut p.guests {
        assert_eq!(say(g, "return net.room"), code);
        assert_eq!(say(g, "return net.stats().direct, net.stats().relayed"), "0 1");
    }
    assert_eq!(say(&mut p.host, "return net.invite(), net.stats().relayed"), format!("{code} 3"));
    say(&mut p.host, "net.leave()");
    run(&mut p, &a, 5.0);
    assert_eq!(p.lost(), None);
    let k = leader(&mut p, &[0, 1, 2]);
    same(&mut p, &[0, 1, 2], 2);
    assert!(say(&mut p.guests[k], ALL).contains("takeover"));
    // Der Code gilt noch, und wer ihn erst jetzt bekommt, findet den Nachfolger
    assert_eq!(say(&mut p.guests[k], "return net.room"), code);
    p.enter(&a, &through_a_relay(4), 3).unwrap();
    run(&mut p, &a, 3.0);
    assert_eq!(say(&mut p.guests[3], "return net.online, #net.players"), "true 4");
}
#[test]
fn a_room_goes_on_when_its_host_vanishes() {
    let a = world("netz_raum_weg");
    let mut p = begin_with(&a, &through_a_relay(3));
    p.air.set(p.host.at, Quality { loss: 1.0, ..Default::default() });
    run(&mut p, &a, 16.0);
    assert_eq!(p.lost(), None);
    leader(&mut p, &[0, 1, 2]);
    same(&mut p, &[0, 1, 2], 2);
}
#[test]
fn mistakes_are_explained() {
    let a = world("netz_raum_falsch");
    let mut g = skald_core::script::Game::new(&a, "s", Default::default()).unwrap();
    let n = g.net.clone().unwrap();
    let join = |to: &str| format!("{:#}", n.borrow_mut().join(to, JoinOpts::default()).unwrap_err());
    assert!(join("ABCD-EFGH-IJK0").contains("typing error"));
    assert!(join("friend@127.0.0.1").contains("room code"));
    // Ohne `relay` in net.toml
    let e = n.borrow_mut().host(HostOpts { room: true, local: true, ..Default::default() }).unwrap_err();
    assert!(format!("{e:#}").contains("relay = "), "{e:#}");
    assert!(g.eval("net.on('room', function() end); return net.room").is_ok_and(|r| r == "nil"));
}
