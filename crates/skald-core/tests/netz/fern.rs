//! Was einem Mitspieler zu fern war, hat danach noch sein Gewicht: Es fällt wieder, sobald hier niemand anders entscheidet.
use super::{Party, opts, run, say, world_of};

const NET: &str =
    "players = 2\n[thing.held]\nmatch = \"tag:player\"\n[thing.kiste]\nmatch = \"name:kiste\"\nrange = 12\n";
const SCENE: &str = r#"
[[entity]]
pos = [0, -0.5, 0]
collider = { shape = "box", size = [60, 0.5, 60] }
[[entity]]
name = "kiste"
pos = [0, 0.5, -5]
mass = 5
collider = { shape = "box", size = [0.5, 0.5, 0.5] }
"#;
const SCRIPT: &str = r#"
net = require("skald/net")
net.on("join", function(p)
    p.figure = world:spawn({ character = "mensch", pos = v3(0, 0, 0), tags = { "player" } })
end)
"#;
#[test]
fn what_was_far_away_still_has_its_weight() {
    let a = world_of("netz_fern", &[("net.toml", NET), ("scenes/s.toml", SCENE), ("scripts/s.luau", SCRIPT)]);
    for back in [false, true] {
        let mut p = Party::new(&a, &opts(1, 0.0, 20, false)).unwrap();
        run(&mut p, &a, 1.0);
        say(&mut p.host, "net.players[1].figure.pos = v3(40, 0, 0)");
        run(&mut p, &a, 1.5);
        assert_eq!(say(&mut p.guests[0], "return world:find('kiste').visible"), "false");
        if back {
            say(&mut p.host, "net.players[1].figure.pos = v3(0, 0, 0)");
            run(&mut p, &a, 1.5);
            assert_eq!(say(&mut p.guests[0], "return world:find('kiste').visible"), "true");
        }
        say(&mut p.guests[0], "net.leave()");
        run(&mut p, &a, 0.5);
        say(&mut p.guests[0], "world:find('kiste').pos = v3(0, 4, -5)");
        run(&mut p, &a, 2.0);
        assert_eq!(say(&mut p.guests[0], "return world:find('kiste').pos.y < 0.7"), "true", "back: {back}");
    }
}
