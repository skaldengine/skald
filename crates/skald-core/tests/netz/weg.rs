//! Wird aus einem laufenden Spiel ein Server, auf dem niemand spielt, erfährt das Skript, dass sein Spieler geht.
use super::{Party, SCENE, opts, run, say, world_of};

const NET: &str = "players = 3\n[thing.held]\nmatch = \"tag:player\"\n";
/// Gibt allen eine Figur, die schon beim Start da sind, und merkt sich, wen es noch für dabei hält
const SCRIPT: &str = r#"
net = require("skald/net")
all, why = {}, ""
local function take(p)
    if p.figure or not net.server then return end
    p.figure = world:spawn({ character = "mensch", pos = v3(p.id * 3, 0, 0), tags = { "player" } })
    all[p] = p.figure
end
function start()
    for _, p in net.players do take(p) end
end
net.on("join", take)
net.on("leave", function(p, reason) all[p], why = nil, reason end)
function count()
    local n, there = 0, 0
    for _, e in all do
        n += 1
        if e.alive then there += 1 end
    end
    return `{n} {there} {why}`
end
"#;
#[test]
fn the_script_hears_that_nobody_plays_on_the_server() {
    let a = world_of("netz_weg", &[("net.toml", NET), ("scenes/s.toml", SCENE), ("scripts/s.luau", SCRIPT)]);
    let mut p = Party::new(&a, &opts(1, 0.0, 20, false)).unwrap();
    run(&mut p, &a, 1.0);
    assert_eq!(say(&mut p.host, "return count()"), "1 1 nobody plays here");
}
