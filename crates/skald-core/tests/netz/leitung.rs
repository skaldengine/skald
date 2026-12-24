//! Leitungen brechen und kommen wieder, Szenen wechseln, der Gastgeber geht.
use super::*;

#[test]
fn lines_break_and_come_back() {
    let a = world("netz_weg");
    let mut p = Party::new(&a, &opts(2, 0.0, 50, true)).unwrap();
    run(&mut p, &a, 2.0);
    let at = p.guests[0].at;
    p.air.set(at, Quality { loss: 1.0, ..Default::default() });
    run(&mut p, &a, 8.0);
    assert_eq!(say(&mut p.host, "return net.players[1].here, #world:all('player')"), "false 2");
    p.air.set(at, Quality::default());
    run(&mut p, &a, 4.0);
    assert_eq!(p.lost(), None);
    assert_eq!(say(&mut p.host, "return net.players[1].here, #world:all('player')"), "true 2");
    assert_eq!(say(&mut p.guests[0], "return #world:all('player'), net.me.figure ~= nil, net.me.id"), "2 true 1");
    // Zu lange weg: Der Platz ist frei, die Figur auch
    p.air.set(at, Quality { loss: 1.0, ..Default::default() });
    run(&mut p, &a, 30.0);
    assert_eq!(say(&mut p.host, "return #net.players, #world:all('player')"), "1 1");
    let log = say(&mut p.host, "return table.concat(log, ', ')");
    assert_eq!(
        log,
        "join Player 1, join Player 2, lost Player 1, back Player 1, lost Player 1, leave Player 1 timeout"
    );
    let own = say(&mut p.guests[0], "return net.online, net.server, log[#log], net.me.figure ~= nil");
    assert_eq!(own, "false true closed timeout true");
}
#[test]
fn scenes_change_and_the_host_leaves() {
    let a = world("netz_szene");
    let mut p = Party::new(&a, &opts(3, 0.02, 40, true)).unwrap();
    run(&mut p, &a, 2.0);
    say(&mut p.guests[0], "world:load('zwei')");
    run(&mut p, &a, 0.5);
    assert_eq!(p.guests[0].game.world.borrow().scene_name, "s");
    say(&mut p.host, "world:load('zwei')");
    run(&mut p, &a, 2.0);
    for g in &mut p.guests {
        assert_eq!(g.game.world.borrow().scene_name, "zwei");
        assert_eq!(say(g, "return #world:all('player'), net.me.figure ~= nil"), "3 true");
    }
    say(&mut p.host, "net.kick(net.players[2], 'enough')");
    run(&mut p, &a, 1.0);
    assert_eq!(say(&mut p.guests[1], "return log[#log], net.online"), "closed kicked: enough false");
    assert_eq!(say(&mut p.guests[0], "return #net.players, #world:all('player')"), "2 2");
    say(&mut p.host, "net.leave()");
    run(&mut p, &a, 1.0);
    assert_eq!(say(&mut p.guests[0], "return log[#log], net.server, #world:all('player')"), "closed host left true 1");
    // Es geht allein weiter
    run(&mut p, &a, 1.0);
}
