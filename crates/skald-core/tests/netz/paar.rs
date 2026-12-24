//! Zwei Leute vor einem Bildschirm in einem Spiel über das Netz: eine Welt, zwei Figuren, beide gehen sofort los.
use super::{NET, SCENE, SCRIPT};
use super::{Party, hilfe, opts, run, say, world_of};

const MORE: &str = r#"
whom = 0
net.on("cheer", function() whom = net.hearer and net.hearer.id end)
net.on("denied", function(n, why) table.insert(log, `denied {n} {why}`) end)
"#;
/// Die Tastatur geht vor, der Controller zurück
const BOT: &str = r#"
return function() return { y = 1, keys = { y = 1 }, pad1 = { y = -1 } } end
"#;
fn world(name: &str, net: &str) -> skald_core::assets::Assets {
    let script = format!("{SCRIPT}{MORE}");
    let files = [
        ("net.toml", net),
        ("scenes/s.toml", SCENE),
        ("scenes/zwei.toml", SCENE),
        ("scripts/s.luau", &script[..]),
        ("scripts/zwei.luau", &script[..]),
        ("bots/paar.luau", BOT),
    ];
    world_of(name, &files)
}
const SIT: &str = "net.person(1, { device = 'keys' }); net.person(2, { device = 'pad1', view = 2, name = 'Anna' })";

#[test]
fn two_people_at_one_computer_join_a_server() {
    let a = world("netz_paar", NET);
    let mut p = Party::new(&a, &opts(2, 0.03, 80, false)).unwrap();
    run(&mut p, &a, 1.0);
    say(&mut p.guests[0], SIT);
    run(&mut p, &a, 3.0);
    assert_eq!(say(&mut p.host, "return #net.players, net.players[3].name, log[#log]"), "3 Anna join Anna");
    let both = "return #net.persons, net.person(2).id, net.person(2).figure ~= nil, #world:all('player')";
    assert_eq!(say(&mut p.guests[0], both), "2 3 true 3");
    assert_eq!(say(&mut p.guests[1], "return #net.persons, #world:all('player')"), "1 3");
    // Jeder mit seinem Gerät, und beide sind hier schon weiter als beim Server
    p.guests[0].game.set_bot(&a, Some("paar")).unwrap();
    run(&mut p, &a, 1.5);
    let far = |m: &mut super::Member, k: usize| {
        say(m, &format!("return net.players[{k}].figure.pos.z")).parse::<f32>().unwrap()
    };
    let (one, two) = (far(&mut p.guests[0], 1), far(&mut p.guests[0], 3));
    assert!(one < -4.0 && two > 4.0, "{one} {two}");
    assert!(one < far(&mut p.host, 1) - 0.1 && two > far(&mut p.host, 3) + 0.1);
    p.guests[0].game.set_bot(&a, None).unwrap();
    run(&mut p, &a, 1.5);
    for k in [1, 3] {
        let (there, here) = (far(&mut p.host, k), far(&mut p.guests[0], k));
        assert!((there - here).abs() < 0.05, "{k}: {there} {here}");
    }
    // Eine Nachricht an ihn kommt zu ihm, eine an alle nur einmal vor diesen Bildschirm
    say(&mut p.host, "net.send_to(net.players[3], 'cheer', 'psst')");
    run(&mut p, &a, 1.0);
    assert_eq!(say(&mut p.guests[0], "return whom, log[#log]"), "3 psst nil nil");
    assert_eq!(say(&mut p.guests[1], "return whom"), "0");
    say(&mut p.host, "net.send('cheer', 'hello')");
    run(&mut p, &a, 1.0);
    let count = "local n = 0; for _, l in log do if l == 'hello nil nil' then n += 1 end end; return n, whom";
    assert_eq!(say(&mut p.guests[0], count), "1 1");
    // Er selbst kann auch etwas sagen
    say(&mut p.host, "net.on('throw', function(p) thrower = p.name end)");
    say(&mut p.guests[0], "net.send_as(net.person(2), 'throw', v3(0, 1, 0))");
    run(&mut p, &a, 1.0);
    assert_eq!(say(&mut p.host, "return thrower"), "Anna");
    // Die nächste Szene
    say(&mut p.host, "world:load('zwei')");
    run(&mut p, &a, 4.0);
    assert_eq!(say(&mut p.guests[0], both), "2 3 true 3");
    say(&mut p.guests[0], "net.person_leaves(2)");
    run(&mut p, &a, 1.0);
    assert_eq!(say(&mut p.host, "return #net.players, #world:all('player'), log[#log]"), "2 2 leave Anna left");
    assert_eq!(say(&mut p.guests[0], "return #net.persons, #world:all('player')"), "1 2");
    // Legt der erste auf, geht der zweite mit, und hier spielen beide weiter
    say(&mut p.guests[0], SIT);
    run(&mut p, &a, 3.0);
    say(&mut p.guests[0], "net.leave()");
    run(&mut p, &a, 1.0);
    assert_eq!(say(&mut p.host, "return #net.players"), "1");
    assert_eq!(say(&mut p.guests[0], "return net.server, #net.persons, #world:all('player')"), "true 2 2");
}
#[test]
fn who_finds_no_place_is_told() {
    let a = world("netz_paar_voll", &NET.replace("players = 6", "players = 2"));
    let mut p = Party::new(&a, &opts(2, 0.0, 40, false)).unwrap();
    run(&mut p, &a, 1.0);
    say(&mut p.guests[0], SIT);
    run(&mut p, &a, 3.0);
    let got = say(&mut p.guests[0], "return #net.persons, log[#log]");
    assert!(got.starts_with("1 denied 2 "), "{got}");
    assert_eq!(p.lost(), None);
}
#[test]
fn at_home_everybody_has_a_place_of_their_own() {
    let a = world("netz_paar_allein", NET);
    let mut g = skald_core::script::Game::new(&a, "s", Default::default()).unwrap();
    hilfe::run(&mut g, &a, 3);
    g.eval(SIT).unwrap();
    hilfe::run(&mut g, &a, 3);
    assert_eq!(g.eval("return #net.players, #world:all('player'), net.person(2).name").unwrap(), "2 2 Anna");
    g.eval("net.person_leaves(2)").unwrap();
    hilfe::run(&mut g, &a, 3);
    assert_eq!(g.eval("return #net.players, #world:all('player'), #net.persons").unwrap(), "1 1 1");
}
/// Auf dem Platz dessen, der ging, sitzt der Nächste. Wer den Alten meint, trifft nicht ihn
#[test]
fn who_left_is_not_the_next_one_in_this_seat() {
    let a = world("netz_paar_platz", NET);
    let mut g = skald_core::script::Game::new(&a, "s", Default::default()).unwrap();
    hilfe::run(&mut g, &a, 3);
    for code in ["old = net.add_bot('Old')", "net.kick(old)", "new = net.add_bot('New')"] {
        g.eval(code).unwrap();
        hilfe::run(&mut g, &a, 3);
    }
    assert_eq!(g.eval("return old.id == new.id, old.here, new.here").unwrap(), "true false true");
    g.eval("net.kick(old)").unwrap();
    hilfe::run(&mut g, &a, 3);
    assert_eq!(g.eval("return new.here, new.name, #net.players").unwrap(), "true New 2");
}
