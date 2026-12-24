//! Klettern und Schwimmen mit einem Server: Die eigene Figur greift sofort zu, und beide rechnen dasselbe. Die anderen
//! sehen, wie sie im Wasser liegt.
use super::{Assets, Member, Party, opts, run, say, world_of};

const NET: &str = "players = 4\n[thing.held]\nmatch = \"tag:player\"\n";
/// Der erste steht vor einer Wand, der zweite schwimmt in einem Becken ohne Rand
const SCENE: &str = r#"
[camera]
pos = [10, 4, 16]
target = [10, 2, 0]
[[entity]]
pos = [0, -0.5, 0]
collider = { shape = "box", size = [80, 0.5, 80] }
[[entity]]
name = "wand"
pos = [0, 4, -4]
climb = true
collider = { shape = "box", size = [4, 4, 2] }
[[water]]
pos = [20, 2.7, 0]
size = [30, 30]
"#;
const SCRIPT: &str = r#"
net = require("skald/net")
traverse = require("skald/traverse")
bodies, seen = {}, {}
net.on("join", function(p)
    p.figure = world:spawn({ character = "mensch", pos = v3(p.id * 20 - 20, 0, 0), tags = { "player" } })
end)
net.move(function(e, input, dt, p)
    local b = bodies[e]
    if not b then
        b = net.keep(e, traverse.new(e, { input = input, cam = false }))
        bodies[e], seen[p.id] = b, {}
    end
    if not b:control(dt) then e.vel = v3(input.x, 0, -input.y) * 4 end
    seen[p.id][b.mode] = true
end)
function saw(id, mode) return seen[id] ~= nil and seen[id][mode] == true end
function body(id) return bodies[net.players[id].figure] end
"#;
/// Der erste läuft gegen die Wand und klettert hinauf, der zweite taucht auf und schwimmt im Bogen
const BOT: &str = r#"
return function()
    if net.me and net.me.id == 2 then
        return { x = math.sin(time.now * 0.6), y = math.cos(time.now * 0.6), jump = true }
    end
    return { y = if time.now < 7 then 1 else 0 }
end
"#;
fn num(m: &mut Member, code: &str) -> f32 {
    say(m, code).parse().unwrap_or_else(|_| panic!("{code}: no number"))
}
fn begin(name: &str) -> (Assets, Party) {
    let files = [("net.toml", NET), ("scenes/s.toml", SCENE), ("scripts/s.luau", SCRIPT), ("bots/kreis.luau", BOT)];
    let a = world_of(name, &files);
    let p = Party::new(&a, &opts(2, 0.03, 80, true)).unwrap();
    (a, p)
}

#[test]
fn climbing_and_swimming_answer_at_once_and_agree_with_the_server() {
    let (a, mut p) = begin("netz_klettern");
    run(&mut p, &a, 12.0);
    assert_eq!(p.lost(), None);
    for (k, mode) in [(1, "climb"), (2, "swim")] {
        let code = format!("return saw({k}, '{mode}')");
        assert_eq!(say(&mut p.host, &code), "true", "the server never saw {k} {mode}");
        assert_eq!(say(&mut p.guests[k - 1], &code), "true", "player {k} never saw itself {mode}");
    }
    let r = p.report();
    println!("{r:#}");
    for g in r["players"].as_array().unwrap() {
        assert!(g["corrections"].as_f64().unwrap() < 60.0 && g["corrected_m"].as_f64().unwrap() < 4.0, "{g}");
        assert!(g["others_off_m"]["mean"].as_f64().unwrap() < 0.1, "{g}");
    }
    // Wenn niemand mehr steuert, sind sie überall am selben Ort und im selben Zustand
    p.guests.iter_mut().for_each(|g| g.game.set_bot(&a, None).unwrap());
    run(&mut p, &a, 3.0);
    for k in 1..=2 {
        let at = |x: &str| format!("return net.players[{k}].figure.pos.{x}");
        for x in ["x", "y", "z"] {
            let (there, here) = (num(&mut p.host, &at(x)), num(&mut p.guests[k - 1], &at(x)));
            assert!((there - here).abs() < 0.15, "player {k}, {x}: {there} at the server, {here} at home");
        }
        let doing = format!("return net.players[{k}].figure:moving()");
        assert_eq!(say(&mut p.host, &doing), say(&mut p.guests[k - 1], &doing));
        // Ausdauer rechnet jeder für sich, und doch gleich
        let left = format!("return body({k}).stamina");
        let (there, here) = (num(&mut p.host, &left), num(&mut p.guests[k - 1], &left));
        assert!((there - here).abs() < 0.05, "player {k}: {there} {here}");
    }
}
#[test]
fn a_swimmer_lies_in_the_water_for_everybody() {
    let (a, mut p) = begin("netz_schwimmen");
    run(&mut p, &a, 9.0);
    // So viel höher als die Hüfte ist der Kopf: aufrecht gut 60 cm
    let code = "local e = net.players[2].figure; return e:bone('head').y - e:bone('hips').y";
    let (mut own, mut far) = (0.0, 0.0);
    for _ in 0..60 {
        p.step(&a).unwrap();
        own += num(&mut p.guests[1], code) / 60.0;
        far += num(&mut p.guests[0], code) / 60.0;
    }
    assert!(own < 0.5, "the swimmer stands upright at home: {own}");
    assert!((own - far).abs() < 0.1, "{own} at home, {far} for the other");
}
