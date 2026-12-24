//! Ein Server mit Gedächtnis: Was in einer Szene schon geschah, gilt für alle, die später dazukommen.
use super::*;

/// Der Server kehrt in eine Szene zurück, aus der eine Kiste fehlt und in der ein Fass dazukam
#[test]
fn everybody_sees_what_the_server_remembers() {
    let a = world_of(
        "netz_gemerkt",
        &[
            ("game.toml", "title = \"t\"\nstart = \"s\"\n[save]\nremember = \"all\"\n"),
            ("net.toml", NET),
            ("scenes/s.toml", SCENE),
            ("scenes/zwei.toml", SCENE),
            ("scripts/s.luau", SCRIPT),
            ("scripts/zwei.luau", SCRIPT),
        ],
    );
    let mut p = Party::new(&a, &opts(2, 0.0, 40, false)).unwrap();
    run(&mut p, &a, 1.0);
    let what = "return balls(), world:find('kiste') ~= nil, world:find('tor') ~= nil, world:find('fass') ~= nil";
    // Im eigenen Spiel dieses Gastes ist das Tor längst fort
    let own = "return store._world.s.tor.gone, store._world.s.kiste == nil, store._world.zwei == nil";
    say(&mut p.guests[0], "store._world = { s = { tor = { gone = true } } }");
    say(&mut p.host, "world:find('kiste'):remove()");
    let barrel = "world:spawn({ name = 'fass', pos = v3(3, 1, -9), tags = { 'ball' }, save = true })";
    say(&mut p.host, barrel);
    say(&mut p.host, "world:load('zwei')");
    run(&mut p, &a, 2.0);
    for m in p.guests.iter_mut().chain([&mut p.host]) {
        assert_eq!(say(m, what), "1 true true false");
    }
    say(&mut p.host, "world:load('s')");
    run(&mut p, &a, 2.0);
    for m in p.guests.iter_mut().chain([&mut p.host]) {
        assert_eq!(say(m, what), "1 false true true");
        assert_eq!(say(m, "return math.round(world:find('fass').pos.x)"), "3");
    }
    assert_eq!(say(&mut p.guests[0], own), "true true true");
    // Wer jetzt erst kommt, hat noch alles aus der Datei
    p.enter(&a, &opts(3, 0.0, 40, false), 2).unwrap();
    run(&mut p, &a, 2.0);
    assert_eq!(say(&mut p.guests[2], what), "1 false true true");
}
