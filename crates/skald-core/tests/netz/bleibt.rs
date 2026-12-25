//! Eine Welt, die bleibt: Der Server fängt neu an oder stürzt ab, und alle finden wieder, was sie hatten.
use super::{BOT, NET, SCENE, SCRIPT, opts, run, say, world_of};
use skald_core::{
    assets::Assets,
    net::{Halt, Party, PartyOpts},
};
use std::path::PathBuf;

const MORE: &str = r#"
net.on("join", function(p)
    p.kept.visits = (p.kept.visits or 0) + 1
    if p.last then p.figure.pos = p.last.pos end
end)
net.on("answer", function(t) said = t end)
function who(name)
    for _, p in net.players do
        if p.name == name then return p end
    end
end
"#;
/// Ein leerer Ordner und ein Spiel, das jede Sekunde sichert
fn begin(name: &str, players: usize, relay: bool) -> (Assets, PartyOpts, Party) {
    let dir: PathBuf = std::env::temp_dir().join(format!("skald_{name}_{}", std::process::id()));
    let _ = std::fs::remove_dir_all(&dir);
    let (net, script) = (format!("{NET}[world]\nevery = 1\n"), format!("{SCRIPT}{MORE}"));
    let files = [
        ("net.toml", &net[..]),
        ("scenes/s.toml", SCENE),
        ("scenes/zwei.toml", SCENE),
        ("scripts/s.luau", &script[..]),
        ("scripts/zwei.luau", &script[..]),
        ("bots/kreis.luau", BOT),
    ];
    let a = world_of(name, &files);
    let o = PartyOpts { world: Some(dir), relay, ..opts(players, 0.02, 40, false) };
    let mut p = Party::new(&a, &o).unwrap();
    run(&mut p, &a, 2.0);
    (a, o, p)
}
fn end(o: &PartyOpts, p: Party) {
    drop(p);
    let _ = std::fs::remove_dir_all(o.world.as_ref().unwrap());
}
/// Ein Befehl, und was der Server darauf sagt
fn order(p: &mut Party, a: &Assets, k: usize, text: &str) -> String {
    say(&mut p.guests[k], &format!("said = nil; net.command([[{text}]])"));
    run(p, a, 0.5);
    say(&mut p.guests[k], "return said")
}
#[test]
fn a_restart_costs_nobody_anything() {
    let (a, o, mut p) = begin("netz_bleibt", 2, false);
    assert_eq!(say(&mut p.host, "return net.world.new, net.world.people, who('Player 1').kept.visits"), "true 2 1");
    // Etwas in einer Szene, die danach niemand mehr sieht, und etwas in der, in der es weitergeht
    say(&mut p.host, "world:find('tor').pos += UP * 3; store.gate = 'open'; world:load('zwei')");
    run(&mut p, &a, 2.0);
    say(&mut p.host, "world:find('tor').pos += UP * 5; who('Player 1').kept.gold = 7");
    say(&mut p.host, "who('Player 1').figure.pos = v3(3, 0, 5)");
    run(&mut p, &a, 0.5);
    let visits: f32 = say(&mut p.host, "return who('Player 1').kept.visits").parse().unwrap();
    p.restart(&a, &o, false).unwrap();
    run(&mut p, &a, 5.0);
    assert_eq!(p.lost(), None);
    assert!(p.ready());
    let now = "local p = who('Player 1'); \
               return world.scene, store.gate, p.kept.gold, math.round(p.figure.pos.z), net.world.new, #net.players";
    assert_eq!(say(&mut p.host, now), "zwei open 7 5 false 2");
    let more: f32 = say(&mut p.host, "return who('Player 1').kept.visits").parse().unwrap();
    assert_eq!(more, visits + 1.0);
    let gate = "return math.round(world:find('tor').pos.y)";
    for g in &mut p.guests {
        assert_eq!(say(g, gate), "6");
    }
    say(&mut p.host, "world:load('s')");
    run(&mut p, &a, 2.0);
    assert_eq!(say(&mut p.host, gate), "4");
    end(&o, p);
}
#[test]
fn a_crash_costs_at_most_what_came_after_the_last_save() {
    let (a, o, mut p) = begin("netz_bleibt_absturz", 2, false);
    say(&mut p.host, "store.chest = 3; who('Player 2').kept.gold = 7");
    // Die Uhr der Runde läuft schneller als die Platte, und gesichert wird erst, wenn die letzte Sicherung fertig ist
    for _ in 0..5 {
        std::thread::sleep(std::time::Duration::from_millis(150));
        run(&mut p, &a, 1.1);
    }
    // Das steht noch nirgends
    say(&mut p.host, "store.chest = 0; who('Player 2').kept.gold = 10");
    p.restart(&a, &o, true).unwrap();
    run(&mut p, &a, 15.0);
    assert_eq!(p.lost(), None);
    assert_eq!(say(&mut p.host, "return store.chest, who('Player 2').kept.gold, #net.players"), "3 7 2");
    end(&o, p);
}
#[test]
fn a_last_save_that_fails_is_told() {
    let (a, o, mut p) = begin("netz_full", 1, false);
    let block = o.world.as_ref().unwrap().join("world.tmp");
    say(&mut p.host, "store.gold = 7");
    std::thread::sleep(std::time::Duration::from_millis(300));
    std::fs::create_dir(&block).unwrap();
    let e = format!("{:#}", p.host.game.close_world(Halt::Stop).unwrap_err());
    assert!(e.contains("The world could not be saved") && e.contains("world.save"), "{e}");
    std::fs::remove_dir(&block).unwrap();
    p.restart(&a, &o, true).unwrap();
    run(&mut p, &a, 1.0);
    p.host.game.close_world(Halt::Stop).unwrap();
    end(&o, p);
}
#[test]
fn a_host_may_do_everything_and_somebody_banned_stays_out() {
    let (a, o, mut p) = begin("netz_rechte", 2, false);
    let code = p.host.game.net.as_ref().unwrap().borrow().lasting.as_ref().unwrap().claim().unwrap().to_string();
    assert!(order(&mut p, &a, 0, "kick \"Player 2\"").contains("only a host or a helper"));
    assert!(order(&mut p, &a, 0, "claim abcdefgh").contains("wrong"));
    assert!(order(&mut p, &a, 0, &format!("claim {code}")).contains("you are now a host"));
    assert!(order(&mut p, &a, 1, &format!("claim {code}")).contains("already has a host"));
    assert_eq!(say(&mut p.guests[1], "return who('Player 1').rank, who('Player 2').rank"), "host player");
    assert_eq!(say(&mut p.guests[0], "return who('Player 1').rank"), "host");
    assert!(order(&mut p, &a, 0, "who").contains("#2 Player 2, player"));
    assert!(order(&mut p, &a, 0, "ban \"Player 2\" 1h rude").contains("banned for 60 min"));
    assert!(p.lost().is_some_and(|t| t.contains("rude")), "{:?}", p.lost());
    p.guests.remove(1);
    let e = format!("{:#}", p.enter(&a, &o, 1).unwrap_err());
    assert!(e.contains("does not let you in: rude"), "{e}");
    p.guests.remove(1);
    // Beides überdauert einen Neustart
    p.restart(&a, &o, false).unwrap();
    run(&mut p, &a, 5.0);
    assert_eq!(say(&mut p.host, "return who('Player 1').rank"), "host");
    assert!(p.enter(&a, &o, 1).is_err());
    p.guests.remove(1);
    assert!(order(&mut p, &a, 0, "bans").contains("Player 2"));
    assert!(order(&mut p, &a, 0, "unban \"Player 2\"").contains("may come back"));
    p.enter(&a, &o, 1).unwrap();
    end(&o, p);
}
#[test]
fn the_code_of_a_room_stays_the_same() {
    let (a, o, mut p) = begin("netz_bleibt_raum", 2, true);
    let code = say(&mut p.host, "return net.room");
    for crash in [false, true] {
        p.restart(&a, &o, crash).unwrap();
        run(&mut p, &a, 18.0);
        assert_eq!(p.lost(), None, "crash: {crash}");
        assert_eq!(say(&mut p.host, "return net.room, #net.players"), format!("{code} 2"));
    }
    end(&o, p);
}
