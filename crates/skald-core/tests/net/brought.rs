use super::{NET, Party, SCENE, opts, run, say, world_of};

const SCRIPT: &str = r#"
net = require("skald/net")
if world.scene == "two" and net.server then
    world:spawn({ name = "racer", car = "gt", pos = v3(0, 1, 0), tags = { "ball" } })
end
"#;

#[test]
fn guests_get_the_cars_the_host_names_with_the_change_of_scene() {
    let files = [
        ("net.toml", NET),
        ("scenes/s.toml", SCENE),
        ("scenes/two.toml", SCENE),
        ("scripts/s.luau", SCRIPT),
        ("scripts/two.luau", SCRIPT),
    ];
    let a = world_of("net_brought", &files);
    let mut p = Party::new(&a, &opts(2, 0.0, 40, false)).unwrap();
    run(&mut p, &a, 1.0);
    say(&mut p.host, "world:load('two', { preload = { 'gt' } })");
    run(&mut p, &a, 3.0);
    for m in p.guests.iter_mut().chain([&mut p.host]) {
        assert_eq!(say(m, "return world.scene, world:find('racer') ~= nil"), "two true");
        assert_eq!(m.game.world.borrow().scene.brought, ["gt"]);
    }
}
