use super::*;

#[test]
fn everybody_sees_what_the_server_remembers() {
    let a = world_of(
        "net_remembered",
        &[
            ("game.toml", "title = \"t\"\nstart = \"s\"\n[save]\nremember = \"all\"\n"),
            ("net.toml", NET),
            ("scenes/s.toml", SCENE),
            ("scenes/two.toml", SCENE),
            ("scripts/s.luau", SCRIPT),
            ("scripts/two.luau", SCRIPT),
        ],
    );
    let mut p = Party::new(&a, &opts(2, 0.0, 40, false)).unwrap();
    run(&mut p, &a, 1.0);
    let what = "return balls(), world:find('crate') ~= nil, world:find('gate') ~= nil, world:find('barrel') ~= nil";
    let own = "return store._world.s.gate.gone, store._world.s.crate == nil, store._world.two == nil";
    say(&mut p.guests[0], "store._world = { s = { gate = { gone = true } } }");
    say(&mut p.host, "world:find('crate'):remove()");
    let barrel = "world:spawn({ name = 'barrel', pos = v3(3, 1, -9), tags = { 'ball' }, save = true })";
    say(&mut p.host, barrel);
    say(&mut p.host, "world:load('two')");
    run(&mut p, &a, 2.0);
    for m in p.guests.iter_mut().chain([&mut p.host]) {
        assert_eq!(say(m, what), "1 true true false");
    }
    say(&mut p.host, "world:load('s')");
    run(&mut p, &a, 2.0);
    for m in p.guests.iter_mut().chain([&mut p.host]) {
        assert_eq!(say(m, what), "1 false true true");
        assert_eq!(say(m, "return math.round(world:find('barrel').pos.x)"), "3");
    }
    assert_eq!(say(&mut p.guests[0], own), "true true true");
    p.enter(&a, &opts(3, 0.0, 40, false), 2).unwrap();
    run(&mut p, &a, 2.0);
    assert_eq!(say(&mut p.guests[2], what), "1 false true true");
}
