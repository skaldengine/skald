//! Gäste mit einem veränderten Programm: Was sie schicken, darf den Server nicht aufhalten und die anderen nicht stören.
use super::{Assets, Party, opts, run, say, world};
use skald_net::{bits::Writer, conn::TALK, line::Dice};

/// Der erste Gast schickt das selbst: über den sicheren Strom oder als Karte
fn send(p: &mut Party, sure: bool, data: Vec<u8>) {
    let mut n = p.guests[0].game.net.as_ref().unwrap().borrow_mut();
    let Some(c) = n.role.follow().and_then(|f| f.door.conn()) else { return };
    if sure {
        c.write(TALK, &data);
    } else {
        c.card(None, data);
    }
}
/// Schickt je Schritt etwas. `true`: Dafür flog er hinaus, und nur er
fn attack(a: &Assets, p: &mut Party, secs: usize, mut one: impl FnMut(&mut Party)) -> bool {
    for _ in 0..secs * 60 {
        one(p);
        p.step(a).unwrap();
        if let Some(why) = p.lost() {
            let log = say(&mut p.host, "return table.concat(log, ', ')");
            assert!(why.starts_with("player 1") && log.contains("leave Player 1 kicked: too much"), "{why}, {log}");
            return true;
        }
    }
    false
}
fn others_play_on(a: &Assets, p: &mut Party) {
    let old: u32 = say(&mut p.host, "return net.state.score").parse().unwrap();
    say(&mut p.guests[1], "net.send('throw', v3(0, 0, -1))");
    run(p, a, 1.0);
    assert_eq!(say(&mut p.guests[1], "return net.state.score"), (old + 1).to_string());
}
#[test]
fn nonsense_throws_only_its_sender_out() {
    let a = world("netz_unsinn");
    let mut p = Party::new(&a, &opts(2, 0.0, 40, false)).unwrap();
    run(&mut p, &a, 1.0);
    let mut d = Dice(9);
    let mut any = move || (0..1 + d.below(300)).map(|_| d.next() as u8).collect::<Vec<u8>>();
    let out = attack(&a, &mut p, 10, |p| {
        send(p, true, any());
        send(p, false, any());
    });
    assert!(out);
    others_play_on(&a, &mut p);
}
#[test]
fn asking_for_everything_again_and_again_ends() {
    let a = world("netz_vonvorn");
    let mut p = Party::new(&a, &opts(2, 0.0, 40, false)).unwrap();
    run(&mut p, &a, 1.0);
    let here = p.guests[0].game.net.as_ref().unwrap().borrow_mut().role.follow().and_then(|f| f.here);
    let epoch = here.unwrap().1;
    let mut w = Writer::new();
    w.put(5, 4);
    w.put(epoch as u32, 8);
    let ready = w.done();
    // Einmal ist erlaubt
    send(&mut p, true, ready.clone());
    assert!(!attack(&a, &mut p, 1, |_| {}));
    assert!(attack(&a, &mut p, 10, |p| send(p, true, ready.clone())));
    others_play_on(&a, &mut p);
}
