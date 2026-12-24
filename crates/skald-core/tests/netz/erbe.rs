//! Der Server geht, einer der Mitspieler macht weiter. Und wer nur zusieht.
use super::{BOT, NET, SCENE, SCRIPT, opts, run, say, world_of};
use skald_core::{
    assets::Assets,
    net::{Party, PartyOpts},
};
use skald_net::line::Quality;

const MORE: &str = r#"
net.on("takeover", function() table.insert(log, "takeover") end)
net.on("watch", function(p) table.insert(log, "watch " .. p.name) end)
net.on("unwatch", function(p) table.insert(log, "unwatch " .. p.name) end)
"#;
pub fn world(name: &str) -> Assets {
    let (net, script) = (format!("hand_over = true\nwatchers = 2\n{NET}"), format!("{SCRIPT}{MORE}"));
    let files =
        [("net.toml", &net[..]), ("scenes/s.toml", SCENE), ("scripts/s.luau", &script[..]), ("bots/kreis.luau", BOT)];
    world_of(name, &files)
}
/// Wer entscheidet unter denen, die noch verbunden sind?
pub fn leader(p: &mut Party, among: &[usize]) -> usize {
    let on: Vec<_> = among.iter().map(|k| (*k, say(&mut p.guests[*k], "return net.online, net.server"))).collect();
    assert!(on.iter().all(|o| o.1.starts_with("true")), "{on:?}");
    let all: Vec<_> = on.iter().filter(|o| o.1 == "true true").collect();
    assert_eq!(all.len(), 1, "{on:?}");
    all[0].0
}
/// Alle sehen dasselbe Spiel wie vorher, und keine Figur ist neu entstanden
pub fn same(p: &mut Party, who: &[usize], score: u32) {
    for k in who {
        let g = &mut p.guests[*k];
        assert_eq!(say(g, "return #world:all('player'), balls(), net.state.score"), format!("3 3 {score}"));
        assert_eq!(say(g, "return #kept == 3 and net.me.figure == own"), "true");
        assert_eq!(say(g, "for _, e in kept do if not e.alive then return 'gone' end end return 'all'"), "all");
    }
}
fn begin(a: &Assets) -> Party {
    begin_with(a, &opts(3, 0.02, 60, true))
}
pub fn begin_with(a: &Assets, o: &PartyOpts) -> Party {
    let mut p = Party::new(a, o).unwrap();
    run(&mut p, a, 2.0);
    for _ in 0..2 {
        say(&mut p.guests[0], "net.send('throw', v3(0, 0.3, -1))");
        run(&mut p, a, 0.3);
    }
    run(&mut p, a, 2.0);
    for g in &mut p.guests {
        say(g, "kept, own = world:all('player'), net.me.figure");
    }
    p
}
#[test]
fn a_player_goes_on_when_the_host_leaves() {
    let a = world("netz_erbe");
    let mut p = begin(&a);
    say(&mut p.host, "net.leave()");
    run(&mut p, &a, 4.0);
    assert_eq!(p.lost(), None);
    let k = leader(&mut p, &[0, 1, 2]);
    same(&mut p, &[0, 1, 2], 2);
    assert!(say(&mut p.guests[k], "return table.concat(log, ', ')").contains("takeover, back"));
    // Es geht wirklich weiter
    let other = (k + 1) % 3;
    say(&mut p.guests[other], "net.send('throw', v3(0, 0.3, -1))");
    run(&mut p, &a, 1.5);
    for g in &mut p.guests {
        assert_eq!(say(g, "return balls(), net.state.score"), "4 3");
    }
    // Und noch einmal
    say(&mut p.guests[k], "net.leave()");
    run(&mut p, &a, 4.0);
    let rest: Vec<usize> = (0..3).filter(|g| *g != k).collect();
    leader(&mut p, &rest);
    for g in rest {
        assert_eq!(
            say(&mut p.guests[g], "return #net.players, #world:all('player'), net.me.figure == own"),
            "2 2 true"
        );
    }
}
#[test]
fn a_player_goes_on_when_the_host_vanishes() {
    let a = world("netz_absturz");
    let mut p = begin(&a);
    p.air.set(p.host.at, Quality { loss: 1.0, ..Default::default() });
    run(&mut p, &a, 12.0);
    assert_eq!(p.lost(), None);
    leader(&mut p, &[0, 1, 2]);
    same(&mut p, &[0, 1, 2], 2);
}
#[test]
fn watchers_see_but_do_not_play() {
    let a = world("netz_zuschauer");
    let o = PartyOpts { watchers: 1, ..opts(2, 0.02, 60, true) };
    let mut p = Party::new(&a, &o).unwrap();
    run(&mut p, &a, 3.0);
    let w = &mut p.guests[2];
    assert_eq!(say(w, "return net.me.watcher, net.me.id, net.me.figure"), "true 7 nil");
    assert_eq!(say(w, "return #net.players, #net.watchers, #world:all('player')"), "2 1 2");
    say(w, "net.send('throw', v3(0, 0.3, -1))");
    run(&mut p, &a, 1.0);
    assert_eq!(
        say(&mut p.host, "return #net.players, #net.watchers, net.state.score, #world:all('player')"),
        "2 1 0 2"
    );
    assert!(say(&mut p.host, "return table.concat(log, ', ')").ends_with("watch Player 3"));
    // Zusehen macht niemanden zum Nachfolger
    say(&mut p.host, "net.leave()");
    run(&mut p, &a, 4.0);
    assert!(leader(&mut p, &[0, 1, 2]) < 2);
}
