//! Läufer in 2D: Die eigene Figur geht sofort los, springt und stößt beim Server genauso, und auf bewegten Dingen steht
//! sie dort, wo der Server sie hat.
use super::{Assets, Member, Party, hilfe::puppe, opts, run, say, world_of};

const NET: &str = r#"
players = 4
[thing.hero]
match = "tag:player"
[thing.lift]
match = "name:lift"
range = 0
fields = { used = "3..9" }
"#;
const SCENE: &str = r#"
[canvas]
[[entity]]
name = "floor"
pos = [0, -1, 0]
body = { size = [60, 1] }
[[entity]]
pos = [-12, 0, 0]
body = { size = [1, 8] }
[[entity]]
pos = [12, 0, 0]
body = { size = [1, 8] }
[[entity]]
name = "lift"
pos = [0, 4, 0]
body = { size = [3, 0.3], one_way = true }
"#;
const SCRIPT: &str = r#"
net = require("skald/net")
heroes = {}
local Mover = { kept = { "state", "dash", "way" } }
Mover.__index = Mover
function Mover.new(who) return setmetatable({ who = who, state = "idle", dash = 0, way = 1 }, Mover) end
function Mover:step(dt, input)
    local who, x = self.who, input.x
    local vx, vy = who.vel.x, who.vel.y
    vx += math.clamp(x * 7 - vx, -80 * dt, 80 * dt)
    if x ~= 0 then self.way = math.sign(x) end
    self.dash = math.max(self.dash - dt, 0)
    if input:pressed("dodge") then self.dash = 0.15 end
    if input:pressed("jump") and who.grounded then vy = 11 end
    if self.dash > 0 then vx, vy = self.way * 16, 0 end
    who.vel = v2(vx, vy)
    self.state = if not who.grounded then "air" elseif math.abs(vx) > 0.4 then "run" else "idle"
end
net.on("join", function(p)
    p.figure = world:spawn({ sprite = { image = "doll" }, pos = v3(p.id * 2 - 8, 0, 0), tags = { "player" },
        body = { kind = "mover", size = { 0.6, 1 } } })
end)
net.move(function(e, input, dt)
    if not heroes[e] then heroes[e] = net.keep(e, Mover.new(e)) end
    heroes[e]:step(dt, input)
end)
moves = false
-- Beim Mitspieler sagte der Server hier noch nichts über ihn
first = world:find("lift").net.used
function tick()
    if net.server and moves then world:find("lift").pos = v3(math.sin(time.now) * 3, 4 + math.sin(time.now * 1.7), 0) end
end
function at(k) local p = net.players[k].figure.pos; return string.format("%.3f %.3f", p.x, p.y) end
"#;
/// Läuft hin und her, springt, rutscht an den Wänden und stößt durch die Luft
const BOT: &str = r#"
return function()
    local t = time.now * 1.1 + (net.me and net.me.id or 0)
    return { x = if math.sin(t) > 0 then 1 else -1, y = 0, jump = t % 0.9 < 0.3, dodge = t % 2.3 < 0.1 }
end
"#;
const RIGHT: &str = "return function() return { x = 1, y = 0 } end";

fn world(name: &str) -> Assets {
    let files = [
        ("net.toml", NET),
        ("scenes/s.toml", SCENE),
        ("scripts/s.luau", SCRIPT),
        ("bots/kreis.luau", BOT),
        ("bots/rechts.luau", RIGHT),
    ];
    let a = world_of(name, &files);
    puppe::doll(&a);
    a
}
fn at(m: &mut Member, k: usize) -> [f32; 2] {
    let t = say(m, &format!("return at({k})"));
    let mut n = t.split(' ').map(|n| n.parse().unwrap());
    [n.next().unwrap(), n.next().unwrap()]
}
fn off(p: &mut Party, k: usize) -> f32 {
    let (a, b) = (at(&mut p.host, k + 1), at(&mut p.guests[k], k + 1));
    (a[0] - b[0]).hypot(a[1] - b[1])
}

#[test]
fn the_own_figure_in_2d_runs_jumps_and_dashes_like_on_the_server() {
    let a = world("netz_flach");
    let mut p = Party::new(&a, &opts(2, 0.03, 80, true)).unwrap();
    run(&mut p, &a, 12.0);
    assert_eq!(p.lost(), None);
    let r = p.report();
    println!("{r:#}");
    for g in r["players"].as_array().unwrap() {
        let get = |k: &str| g[k].as_f64().unwrap();
        assert!(get("corrections") < 12.0 && get("corrected_m") < 4.0, "{g}");
        assert!(g["others_off_m"]["mean"].as_f64().unwrap() < 0.1, "{g}");
    }
    p.guests.iter_mut().for_each(|g| g.game.set_bot(&a, None).unwrap());
    run(&mut p, &a, 2.0);
    // Ein Stoß, von dem nur der Server weiß
    say(&mut p.host, "for _, p in net.players do p.figure.vel = v3(3, 9, 0) end");
    run(&mut p, &a, 0.25);
    assert!((0..2).all(|k| at(&mut p.guests[k], k + 1)[1] > 0.3));
    run(&mut p, &a, 2.0);
    for k in 0..2 {
        assert!(off(&mut p, k) < 0.03, "player {}", k + 1);
        assert_eq!(say(&mut p.guests[k], "return heroes[net.me.figure].state, #net.players"), "idle 2");
    }
}
#[test]
fn the_own_figure_in_2d_answers_before_the_server_knows() {
    let a = world("netz_flach_gleich");
    let mut p = Party::new(&a, &opts(1, 0.0, 200, false)).unwrap();
    run(&mut p, &a, 3.0);
    let (here, there) = (at(&mut p.guests[0], 1)[0], at(&mut p.host, 1)[0]);
    p.guests[0].game.set_bot(&a, Some("rechts")).unwrap();
    run(&mut p, &a, 0.07);
    assert!(at(&mut p.guests[0], 1)[0] > here + 0.05, "it waits for the server");
    assert_eq!(at(&mut p.host, 1)[0], there);
    run(&mut p, &a, 1.0);
    p.guests[0].game.set_bot(&a, None).unwrap();
    run(&mut p, &a, 1.5);
    assert!(off(&mut p, 0) < 0.03 && at(&mut p.host, 1)[0] > there + 5.0);
}
#[test]
fn whoever_stands_on_a_lift_in_2d_stands_on_it_everywhere() {
    let a = world("netz_flach_lift");
    let mut p = Party::new(&a, &opts(1, 0.02, 80, false)).unwrap();
    run(&mut p, &a, 2.0);
    assert_eq!(say(&mut p.guests[0], "return first"), "3");
    say(&mut p.host, "moves = true");
    run(&mut p, &a, 0.5);
    say(&mut p.host, "net.players[1].figure.pos = world:find('lift').pos + v3(0.2, 0.36, 0)");
    run(&mut p, &a, 2.0);
    let fixes = |m: &mut Member| say(m, "return net.stats().corrections").parse::<f32>().unwrap();
    let before = fixes(&mut p.guests[0]);
    let way =
        "local d = net.players[1].figure.pos - world:find('lift').pos; return string.format('%.2f %.2f', d.x, d.y)";
    for _ in 0..8 {
        run(&mut p, &a, 0.5);
        let (there, here) = (say(&mut p.host, way), say(&mut p.guests[0], way));
        let of = |t: &str| t.split(' ').map(|n| n.parse::<f32>().unwrap()).collect::<Vec<_>>();
        let (a, b) = (of(&there), of(&here));
        assert!((a[1] - 0.3).abs() < 0.02, "it fell from the lift: {there}");
        assert!((a[0] - b[0]).abs() < 0.03 && (a[1] - b[1]).abs() < 0.03, "{there} and {here}");
    }
    assert!(fixes(&mut p.guests[0]) - before < 3.0);
}
