//! Alle rechnen alles: mit `model = "rollback"` spult jeder zurück, wenn eine Eingabe anders war als angenommen.
use super::{Member, Party, SCENE, hilfe, opts, run, say, world_of};
use skald_core::{script::Game, world::Goto};

pub(super) const NET: &str = r#"
model = "rollback"
players = 4
[thing.held]
match = "tag:player"
fields = { health = "0..100", hits = "0..999" }
[thing.ball]
match = "tag:ball"
[state]
score = "0..9999"
[message.wish]
from = "client"
args = ["text 20"]
[message.cheer]
args = ["text"]
"#;
/// Zufall, Tabellen, Variablen in Funktionen, Physik, Entstehen und Vergehen: alles muss zurückkönnen
pub(super) const SCRIPT: &str = r#"
net = require("skald/net")
log = {}
local thrown = 0
store.game = { throws = 0 }
local balls = {}
wild = 0
net.on("join", function(p)
    p.figure = world:spawn({ character = "mensch", pos = v3(p.id * 3, 0, 0), tags = { "player" } })
    p.figure.net.health = 100
    p.data.charge = 0
    table.insert(log, "join " .. p.name)
end)
net.on("leave", function(p, why) table.insert(log, "leave " .. p.name) end)
net.on("closed", function(why) table.insert(log, "closed " .. why) end)
net.on("wish", function(p, text) table.insert(log, p.name .. ": " .. text) end)
net.on("cheer", function() table.insert(log, "cheer") end)
net.move(function(e, input, dt, p)
    e.vel = v3(input.x, 0, -input.y) * 5
    if input:pressed("jump") and e.grounded then e.jump = 6 end
    p.data.charge += dt
    if input:pressed("attack") and p.data.charge > 0.3 then
        p.data.charge = 0
        thrown += 1
        store.game.throws += 1
        local b = world:spawn({ pos = e.pos + UP * 2.2, tags = { "ball" }, mass = 1,
            collider = { shape = "sphere", size = { 0.2 } } })
        b:push(v3(rand(-3, 3), 3, rand(-3, 3)))
        table.insert(balls, b)
        net.state.score += thrown % 7
        net.after(1.5, function()
            local i = table.find(balls, b)
            table.remove(balls, i)
            b:remove()
            if e.alive then e.net.hits += 1 end
        end)
    end
end)
function tick()
    if wild > 0 and net.me and net.me.figure then net.me.figure.net.health -= 1 end
end
"#;
const BOT: &str = r#"
local n = 0
return function()
    n += 1
    local k = if net.me then net.me.id else 0
    local a = n * 0.021 + k
    return { x = math.sin(a), y = math.cos(a * 1.7), jump = n % (90 + k) < 8, attack = n % (47 + k * 5) < 6 }
end
"#;
fn world(name: &str) -> super::Assets {
    world_of(
        name,
        &[
            ("net.toml", NET),
            ("scenes/s.toml", SCENE),
            ("scenes/zwei.toml", SCENE),
            ("scripts/s.luau", SCRIPT),
            ("scripts/zwei.luau", SCRIPT),
            ("bots/kreis.luau", BOT),
        ],
    )
}
const STATE: &str = "return net.state.score, store.game.throws, #world:all('ball'), #world:all('player'), #net.players";

#[test]
fn everybody_computes_the_same_game() {
    let a = world("roll_gleich");
    let mut p = Party::new(&a, &opts(3, 0.05, 60, true)).unwrap();
    run(&mut p, &a, 8.0);
    assert!(p.ready(), "{:?}", p.lost());
    // Einer kommt spät und rechnet alles nach
    p.enter(&a, &opts(4, 0.05, 60, true), 3).unwrap();
    run(&mut p, &a, 8.0);
    let r = p.report();
    println!("{r:#}");
    for g in r["players"].as_array().unwrap() {
        let get = |k: &str| g[k].as_f64().unwrap();
        assert!(get("desyncs") == 0.0 && get("steps") > 900.0 && get("steps_computed_again") > 200.0, "{g}");
        assert!(get("received_kb_per_s") < 14.0, "{g}");
    }
    // Ruhe, bis bei allen alles feststeht
    p.guests.iter_mut().for_each(|g| g.game.set_bot(&a, None).unwrap());
    run(&mut p, &a, 3.0);
    let host = say(&mut p.host, STATE);
    // Der eine Ball ist die Kiste der Szene
    assert!(host.ends_with(" 1 4 4") && !host.starts_with("0 "), "{host}");
    for g in &mut p.guests {
        assert_eq!(say(g, STATE), host);
    }
    say(&mut p.guests[1], "net.send('wish', 'more')");
    run(&mut p, &a, 1.0);
    for g in &mut p.guests {
        assert_eq!(say(g, "return log[#log]"), "Player 2: more");
    }
}
#[test]
fn a_player_says_only_what_players_may_say() {
    let a = world("roll_says");
    let mut p = Party::new(&a, &opts(2, 0.0, 30, false)).unwrap();
    let text = |s: &str| vec![skald_net::share::Value::Text(s.into())];
    {
        let mut n = p.guests[1].game.net.as_ref().unwrap().borrow_mut();
        let of = |name: &str| n.rules.messages.iter().position(|m| m.name == name).unwrap();
        let (cheer, wish) = (of("cheer"), of("wish"));
        assert!(n.say_all(cheer, text("go")) && n.say_all(wish, text("a\u{202e}b")));
    }
    run(&mut p, &a, 1.0);
    for g in p.guests.iter_mut().chain([&mut p.host]) {
        assert_eq!(say(g, "return log[#log], table.find(log, 'cheer')"), "Player 2: ab nil");
    }
}
#[test]
fn a_difference_is_named() {
    let a = world("roll_anders");
    let mut p = Party::new(&a, &opts(2, 0.0, 30, false)).unwrap();
    run(&mut p, &a, 2.0);
    say(&mut p.guests[1], "wild = 1");
    run(&mut p, &a, 3.0);
    let r = p.report();
    let what = r["players"][1]["last_desync"].as_str().unwrap_or_default();
    assert!(what.contains("net.health is") && what.contains("at the host"), "{r:#}");
    // Neu gerechnet ist es wieder dasselbe
    assert_eq!(r["players"][1]["desyncs"], 1.0);
    assert_eq!(say(&mut p.guests[1], "return net.me.figure.net.health, wild"), "100 0");
}
#[test]
fn lines_break_scenes_change_and_the_host_leaves() {
    let a = world("roll_weg");
    let mut p = Party::new(&a, &opts(2, 0.02, 40, true)).unwrap();
    run(&mut p, &a, 2.0);
    let at = p.guests[0].at;
    p.air.set(at, skald_net::line::Quality { loss: 1.0, ..Default::default() });
    run(&mut p, &a, 5.0);
    p.air.set(at, Default::default());
    run(&mut p, &a, 4.0);
    assert_eq!(p.lost(), None);
    let steps = |m: &mut Member| m.game.net.as_ref().unwrap().borrow_mut().round().unwrap().roll.tick;
    let (h, g) = (steps(&mut p.host), steps(&mut p.guests[0]));
    assert!(g.abs_diff(h) < 40, "{h} {g}");
    say(&mut p.host, "world:load('zwei')");
    run(&mut p, &a, 2.0);
    for g in &mut p.guests {
        assert_eq!(g.game.world.borrow().scene_name, "zwei");
        assert_eq!(say(g, "return #world:all('player'), net.me.figure ~= nil"), "2 true");
    }
    say(&mut p.host, "net.leave()");
    run(&mut p, &a, 1.0);
    assert_eq!(say(&mut p.guests[0], "return log[#log], net.online, #world:all('player')"), "closed host left false 1");
    run(&mut p, &a, 1.0);
}
/// Auch die Stimmung und die Schwerkraft des Augenblicks, in dem gespeichert wurde
#[test]
fn everybody_begins_where_the_save_ends() {
    let a = world("roll_stand");
    let mut p = Party::new(&a, &opts(2, 0.0, 30, false)).unwrap();
    run(&mut p, &a, 1.0);
    let saved = serde_json::json!({ "_here": { "scene": "zwei", "rules": { "gravity": [0, -3, 0] } } });
    let goto = Goto { scene: "zwei".into(), seam: None, store: saved.as_object().cloned() };
    p.host.game.world.borrow_mut().goto = Some(goto);
    run(&mut p, &a, 2.0);
    for m in p.guests.iter_mut().chain([&mut p.host]) {
        let now = say(m, "return world.restored, math.round(world:gravity().y), #world:all('player')");
        assert_eq!(now, "true -3 2");
    }
}
#[test]
fn alone_nothing_is_kept_and_waiting_is_refused() {
    let a = world("roll_allein");
    let mut g = Game::new(&a, "s", Default::default()).unwrap();
    g.set_bot(&a, Some("kreis")).unwrap();
    hilfe::run(&mut g, &a, 200);
    let n = g.net.clone().unwrap();
    assert_eq!(n.borrow_mut().round().unwrap().again, 0);
    assert_eq!(g.eval("return net.online, #net.players, net.state.score > 0").unwrap(), "false 1 true");
    let mut p = Party::new(&a, &opts(1, 0.0, 30, true)).unwrap();
    run(&mut p, &a, 1.0);
    p.guests[0].game.eval("go(function() wait(9) end)").unwrap();
    let e = (0..60).find_map(|_| p.step(&a).err()).expect("no error");
    assert!(format!("{e:#}").contains("net.after"), "{e:#}");
}
