//! Bilder in 2D gehen über die Leitung: ihre Bewegung, wohin sie schauen, und was ein Skript an den Knochen ändert.
use super::{Party, hilfe::puppe, opts, run, say, world_of};

const NET: &str = r#"
players = 4
[thing.doll]
match = "name:doll"
[thing.box]
match = "name:box"
[thing.hero]
match = "tag:player"
"#;
const SCENE: &str = r#"
[canvas]
[[entity]]
name = "floor"
pos = [0, -1, 0]
body = { size = [40, 1] }
[[entity]]
name = "doll"
sprite = { image = "doll" }
[[entity]]
name = "box"
pos = [4, 3, 0]
body = { kind = "loose" }
"#;
const SCRIPT: &str = r#"
net = require("skald/net")
net.on("join", function(p)
    p.figure = world:spawn({ sprite = { image = "doll" }, pos = v3(p.id, 0, 0), tags = { "player" },
        body = { kind = "mover", size = { 0.6, 1 } } })
end)
net.move(function(e, input) e.vel = v3(input.x * 4, e.vel.y, 0) end)
"#;

#[test]
fn bones_and_clips_look_alike_everywhere() {
    let a = world_of("netz_bild", &[("net.toml", NET), ("scenes/s.toml", SCENE), ("scripts/s.luau", SCRIPT)]);
    puppe::doll(&a);
    let mut p = Party::new(&a, &opts(2, 0.03, 60, false)).unwrap();
    run(&mut p, &a, 2.0);
    let change = "local d = world:find('doll'); d:turn('arm', -30); d:reach('aim', v3(2, -1, 0)); d.flip = true
        d:part('arm', 'glove'); d:part('leg', false); d:play('walk'); d:play('breathe')";
    say(&mut p.host, change);
    run(&mut p, &a, 1.0);
    let want = "walk | arm=-30 | aim=2,-1 | arm=glove leg= | breathe";
    assert_eq!(puppe::state(&p.host.game, "doll"), want);
    // Wer später kommt, sieht dasselbe
    p.enter(&a, &opts(3, 0.03, 60, false), 2).unwrap();
    run(&mut p, &a, 2.0);
    for g in &mut p.guests {
        assert_eq!(puppe::state(&g.game, "doll"), want);
        assert_eq!(say(g, "return world:find('doll').flip, #world:all('player')"), "true 3");
        let fell = say(g, "return world:find('box').pos.y").parse::<f32>().unwrap();
        assert!(fell < 0.2, "the box stays up at {fell}");
    }
    let back = "local d = world:find('doll'); d:turn('arm', nil); d:reach('aim', nil); d:part('arm', nil)
        d:part('leg', nil); d:stop(); d:play('fall'); d.pos = v3(-3, 0, 0)";
    say(&mut p.host, back);
    run(&mut p, &a, 1.5);
    for g in &mut p.guests {
        assert_eq!(puppe::state(&g.game, "doll"), "fall |  |  |  | ");
        assert_eq!(say(g, "return math.round(world:find('doll').pos.x)"), "-3");
    }
    // Eine zu Ende gegangene Bewegung bleibt an ihrem Ende stehen
    let done = |m: &super::Member| {
        let w = m.game.world.borrow();
        w.get(w.find("doll").unwrap()).unwrap().sprite.as_ref().unwrap().play.done
    };
    assert!(p.guests.iter().all(done));
}
