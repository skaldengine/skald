//! Miteinander reden: Wer hört wen? Statt eines Mikrofons spricht hier die Prüfung, statt der Lautsprecher zählt sie.
use super::{BOT, NET, SCENE, SCRIPT, opts, run, say, world_of};
use skald_core::{assets::Assets, net::Party};

const VOICE: &str = "[voice]\nto = \"near\"\nrange = 15\n";

fn begin(name: &str) -> (Assets, Party) {
    let net = format!("{NET}{VOICE}");
    let files =
        [("net.toml", &net[..]), ("scenes/s.toml", SCENE), ("scripts/s.luau", SCRIPT), ("bots/kreis.luau", BOT)];
    let a = world_of(name, &files);
    let mut p = Party::new(&a, &opts(3, 0.0, 40, false)).unwrap();
    run(&mut p, &a, 1.0);
    (a, p)
}
/// Der Erste redet eine Sekunde. Wie viele Stücke kommen bei jedem an, und tragen sie einen Ort?
fn talk(a: &Assets, p: &mut Party, size: usize, per_step: usize) -> Vec<(usize, bool)> {
    let mut got = vec![(0, false); p.guests.len()];
    for n in 0..75u16 {
        if n < 60 {
            let one = (n, vec![7u8; size]);
            p.guests[0].game.world.borrow_mut().others.calls.said.extend(std::iter::repeat_n(one, per_step));
        }
        p.step(a).unwrap();
        for (g, got) in p.guests.iter_mut().zip(&mut got) {
            for c in g.game.world.borrow_mut().others.calls.heard.drain(..) {
                assert!(c.seat == 0 && c.data == vec![7u8; size], "{c:?}");
                *got = (got.0 + 1, c.from.is_some());
            }
        }
    }
    got
}
#[test]
fn the_server_decides_who_hears_whom() {
    let (a, mut p) = begin("netz_stimme");
    assert_eq!(say(&mut p.guests[0], "net.talk(true) return net.can_talk"), "false");
    // Die Figuren stehen 10 m auseinander
    let r = talk(&a, &mut p, 60, 1);
    assert!(r[0].0 == 0 && r[1].0 > 40 && r[1].1 && r[2].0 == 0, "{r:?}");
    // Rot sind der Erste und der Dritte
    say(&mut p.host, "net.voice_to('team')");
    let r = talk(&a, &mut p, 60, 1);
    assert!(r[1].0 == 0 && r[2].0 > 40 && !r[2].1, "{r:?}");
    say(&mut p.host, "net.voice_to('all')");
    say(&mut p.guests[2], "net.players[1].muted = true");
    let r = talk(&a, &mut p, 60, 1);
    assert!(r[1].0 > 40 && r[2].0 == 0, "{r:?}");
    say(&mut p.host, "net.players[1].muted = true");
    assert!(talk(&a, &mut p, 60, 1).iter().all(|r| r.0 == 0));
    assert!(p.guests[0].game.eval("net.voice_to('all')").unwrap_err().to_string().contains("only the server"));
}
#[test]
fn nobody_can_flood_the_others_with_speech() {
    let (a, mut p) = begin("netz_stimmenflut");
    say(&mut p.host, "net.voice_to('all')");
    let r = talk(&a, &mut p, 60, 8);
    // Eine Sekunde: 60 und der Vorrat
    assert!((50..=95).contains(&r[1].0), "{r:?}");
    assert_eq!(p.lost(), None);
}
