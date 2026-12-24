//! Ein Gast mit einem veränderten Programm soll niemanden hinter einer Wand finden: Es kommt gar nicht erst an.
use super::{Assets, Party, opts, run, say, world_of};

const NET: &str = r#"
players = 6
[thing.held]
match = "tag:player"
sight = true
open = ["team"]
fields = { health = "0..100", team = "red|blue" }
"#;
/// Eine Mauer zwischen beiden Hälften, die Kamera weit weg davon
const SCENE: &str = r#"
[camera]
pos = [0, 2, 40]
[[entity]]
pos = [0, -0.5, 0]
collider = { shape = "box", size = [60, 0.5, 60] }
[[entity]]
name = "mauer"
pos = [0, 3, 0]
collider = { shape = "box", size = [0.3, 3, 25] }
"#;
/// Rot 1 steht links, Blau 2 und Rot 3 rechts
const SCRIPT: &str = r#"
net = require("skald/net")
net.on("join", function(p)
    local x = if p.id == 1 then -8 else 8
    p.figure = world:spawn({ character = "mensch", pos = v3(x, 0, p.id * 2), tags = { "player" } })
    p.figure.net.health = 70
    p.figure.net.team = if p.id == 2 then "blue" else "red"
end)
net.move(function(e) e.vel = v3() end)
function him(k) return net.players[k].figure end
function what(k)
    local e = him(k)
    return `{e.net.hidden} {e.net.team} {e.net.health} {e.visible} {math.round(e.pos.x)}`
end
function known(k)
    local all = {}
    for _, p in net.known_to(him(k)) do table.insert(all, p.id) end
    return table.concat(all, " ")
end
"#;
fn world(name: &str) -> Assets {
    world_like(name, NET)
}
fn world_like(name: &str, net: &str) -> Assets {
    world_of(name, &[("net.toml", net), ("scenes/s.toml", SCENE), ("scripts/s.luau", SCRIPT)])
}
#[test]
fn nobody_behind_a_wall_is_sent() {
    let a = world("netz_wand");
    let mut p = Party::new(&a, &opts(3, 0.0, 40, false)).unwrap();
    run(&mut p, &a, 2.5);
    // Von einem Gegner ist nur bekannt, was jeder wissen darf, von den eigenen Leuten alles
    let far = say(&mut p.guests[0], "return what(2)");
    assert!(far.starts_with("true blue 0 false"), "{far}");
    assert_ne!(far.split(' ').next_back(), Some("8"), "{far}");
    assert_eq!(say(&mut p.guests[0], "return what(3)"), "false red 70 true 8");
    assert_eq!(say(&mut p.guests[1], "return what(3)"), "false red 70 true 8");
    assert_eq!(say(&mut p.host, "return known(2)"), "2 3");
    // Zu hören ist er auch durch die Mauer, aber nicht ewig
    say(&mut p.host, "net.reveal(him(2), 1, 30)");
    run(&mut p, &a, 0.5);
    assert_eq!(say(&mut p.guests[0], "return what(2)"), "false blue 70 true 8");
    run(&mut p, &a, 1.5);
    assert!(say(&mut p.guests[0], "return what(2)").starts_with("true blue 70 false"));
    say(&mut p.host, "net.reveal(him(2), 1, 5)");
    run(&mut p, &a, 0.5);
    assert!(say(&mut p.guests[0], "return what(2)").starts_with("true"));
}
#[test]
fn whoever_steps_out_is_there_and_goes_again() {
    let a = world("netz_ecke");
    let mut p = Party::new(&a, &opts(3, 0.0, 40, false)).unwrap();
    run(&mut p, &a, 2.0);
    say(&mut p.host, "him(2).pos = v3(-8, 0, -6)");
    run(&mut p, &a, 1.0);
    assert_eq!(say(&mut p.guests[0], "return what(2)"), "false blue 70 true -8");
    say(&mut p.host, "him(2).pos = v3(8, 0, -6)");
    run(&mut p, &a, 2.5);
    let gone = say(&mut p.guests[0], "return what(2)");
    assert!(gone.starts_with("true blue 70 false"), "{gone}");
    // Wer fiel, sieht durch die Augen eines Mitspielers
    say(&mut p.host, "net.players[1].watching = him(3)");
    run(&mut p, &a, 1.0);
    assert_eq!(say(&mut p.guests[0], "return what(2)"), "false blue 70 true 8");
    say(&mut p.host, "net.players[1].watching = nil");
    run(&mut p, &a, 2.0);
    assert!(say(&mut p.guests[0], "return what(2)").starts_with("true"));
    say(&mut p.host, "net.players[1].sees_all = true");
    run(&mut p, &a, 0.5);
    assert_eq!(say(&mut p.guests[0], "return what(2)"), "false blue 70 true 8");
}
/// Vor einem Bildschirm sieht jeder, was einer von ihnen sieht, und nur so lange, wie der da ist
#[test]
fn two_at_one_computer_share_what_they_see() {
    let a = world("netz_wand_paar");
    let mut p = Party::new(&a, &opts(3, 0.0, 40, false)).unwrap();
    run(&mut p, &a, 2.5);
    assert!(say(&mut p.guests[0], "return what(2)").starts_with("true"));
    say(&mut p.guests[0], "net.person(1, { device = 'keys' }); net.person(2, { device = 'pad1', view = 2 })");
    run(&mut p, &a, 3.0);
    assert_eq!(say(&mut p.guests[0], "return what(2)"), "false blue 70 true 8");
    assert_eq!(say(&mut p.host, "return known(2)"), "2 3 4");
    say(&mut p.guests[0], "net.person_leaves(2)");
    run(&mut p, &a, 2.5);
    assert!(say(&mut p.guests[0], "return what(2)").starts_with("true"));
}
/// Freie Sicht, aber weiter weg als nötig: Der Server sucht dort nicht einmal nach ihm
#[test]
fn nobody_is_shown_further_than_people_can_see() {
    let a = world_like("netz_wand_weit", &NET.replace("sight = true", "sight = 30"));
    let mut p = Party::new(&a, &opts(3, 0.0, 40, false)).unwrap();
    run(&mut p, &a, 0.5);
    say(&mut p.host, "him(2).pos = v3(-8, 0, 23)");
    run(&mut p, &a, 1.5);
    assert_eq!(say(&mut p.guests[0], "return what(2)"), "false blue 70 true -8");
    assert_eq!(say(&mut p.host, "return net.knows(net.players[1], him(2))"), "true");
    say(&mut p.host, "him(2).pos = v3(-8, 0, 48)");
    run(&mut p, &a, 2.0);
    assert!(say(&mut p.guests[0], "return what(2)").starts_with("true"));
    let rays = say(&mut p.host, "return net.stats(net.players[1]).rays_per_step").parse::<f32>().unwrap();
    assert!(rays > 0.0);
    // Das Skript darf es enger machen
    say(&mut p.host, "him(2).pos = v3(-8, 0, 23); net.see(12)");
    run(&mut p, &a, 1.5);
    assert_eq!(say(&mut p.host, "return net.knows(net.players[1], him(2))"), "false");
    say(&mut p.host, "net.see()");
    run(&mut p, &a, 1.5);
    assert_eq!(say(&mut p.guests[0], "return what(2)"), "false blue 70 true -8");
}
