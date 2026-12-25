//! Eine Simulation für alle: Die Mitspieler sehen dieselbe Stadt wie der Server und bauen mit. Ob nur er rechnet
//! oder alle, darf niemand merken.
use super::{Party, opts, run, say, world_of};

const NET: &str = "players = 4\nhand_over = true\n";
const SCENE: &str = "sim = \"dorf\"\n[camera]\npos = [0, 20, 0]\n";
pub(super) const SIM: &str = r#"
[ground]
area = [-60, -60, 60, 60]
cell = 4
[building.hut]
size = [8, 8]
homes = 4
[people]
start = 10
[road.lane]
width = 5
[[start.road]]
kind = "lane"
points = [[-50, 0], [50, 0]]
[kind.hare]
start = 20
speed = 3
[[rule]]
for = "hare"
go = "wander()"
"#;
const SCRIPT: &str = r#"
net = require("skald/net")
log = {}
net.on("join", function(p) end)
on("refused", function(e) table.insert(log, e.what .. ": " .. e.why) end)
"#;
const SEEN: &str = "return sim:count('buildings'), sim:count('people'), sim:count('hare')";

#[test]
fn everybody_builds_the_same_town() {
    build_together("netz_stadt", SIM);
}
#[test]
fn everybody_calculates_the_same_town() {
    build_together("netz_stadt_alle", &format!("[share]\nway = \"together\"\n{SIM}"));
}
fn build_together(name: &str, sim: &str) {
    let files = [("net.toml", NET), ("scenes/s.toml", SCENE), ("sims/dorf.toml", sim), ("scripts/s.luau", SCRIPT)];
    let a = world_of(name, &files);
    let mut p = Party::new(&a, &opts(2, 0.03, 60, false)).unwrap();
    run(&mut p, &a, 2.0);
    assert_eq!(say(&mut p.guests[0], "return sim.loaded"), "1");
    // Was schon hier nicht geht, wird gar nicht erst erbeten
    let why = say(&mut p.guests[0], "return select(2, sim:build('hut', v3(10, 0, 45)))");
    assert!(why.contains("street"), "{why}");
    say(&mut p.guests[0], "sim:build('hut', v3(10, 0, 8))");
    // Das hätte nur der Server gedurft
    say(&mut p.guests[0], "sim:spawn('hare', { pos = v3(0, 0, 20) })");
    run(&mut p, &a, 1.0);
    say(&mut p.host, "sim.allow = function(p, what) return what ~= 'undo', 'not you' end");
    say(&mut p.guests[1], "sim:undo()");
    say(&mut p.guests[1], "sim.paused = true");
    run(&mut p, &a, 3.0);
    let all = say(&mut p.host, SEEN);
    assert!(all.starts_with("1 ") && all.ends_with(" 20"), "{all}");
    let steps = say(&mut p.host, "return sim.steps, sim.paused");
    assert!(steps.ends_with("true"), "{steps}");
    for g in &mut p.guests {
        assert_eq!(say(g, SEEN), all);
        assert_eq!(say(g, "return sim.steps, sim.paused"), steps);
    }
    assert_eq!(say(&mut p.guests[1], "return table.concat(log, ', ')"), "undo: not you");
    assert_eq!(say(&mut p.guests[0], "return #log"), "0");
    say(&mut p.guests[0], "sim.paused = false");
    // Dasselbe Haus noch einmal, zwanzig Meter weiter
    let copy = "c = sim:copy({ v3(4, 0, 3), v3(16, 0, 3), v3(16, 0, 13), v3(4, 0, 13) })";
    assert_eq!(say(&mut p.guests[1], &format!("{copy} return #c.buildings, #c.roads")), "1 0");
    let there = "local t = sim:paste(c, v3(30, 0, 8), 0) return t.why == '', t.fits, t.built";
    assert_eq!(say(&mut p.guests[1], there), "true 1 true");
    run(&mut p, &a, 2.0);
    assert!(say(&mut p.host, SEEN).starts_with("2 "));
    for g in &mut p.guests {
        assert!(say(g, SEEN).starts_with("2 "));
    }
    // Der Server geht, die Stadt bleibt
    say(&mut p.host, "net.leave()");
    run(&mut p, &a, 4.0);
    assert_eq!(p.lost(), None);
    let count = |p: &mut Party| -> Vec<u32> {
        p.guests.iter_mut().map(|g| say(g, "return sim.steps").parse().unwrap()).collect()
    };
    let before = count(&mut p);
    run(&mut p, &a, 3.0);
    for (now, was) in count(&mut p).into_iter().zip(before) {
        assert!(now > was + 6, "{was} {now}");
    }
    for g in &mut p.guests {
        assert!(say(g, SEEN).starts_with("2 "));
    }
}
