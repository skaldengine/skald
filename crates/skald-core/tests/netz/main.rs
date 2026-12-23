//! Ein Server und mehrere Mitspieler an einer gerechneten schlechten Leitung.
mod bild;
mod boese;
mod erbe;
mod fern;
mod flach;
#[allow(dead_code)]
#[path = "../hilfe/mod.rs"]
mod hilfe;
mod immer;
#[allow(dead_code)]
#[path = "../laufen/hilfe.rs"]
mod mensch;
mod paar;
mod rennen;
mod stadt;
mod stimme;
mod wagen;
mod wand;
mod weg;
mod zurueck;

use skald_asset::MeshInfo;
use skald_core::{
    assets::Assets,
    net::{Member, Party, PartyOpts},
};
use skald_net::line::{MS, Quality};
use std::sync::Arc;

const NET: &str = r#"
players = 6
grace = 20
[thing.held]
match = "tag:player"
fields = { health = "0..100", cooldown = "0..2 step 0.01", team = "red|blue" }
[thing.ball]
match = "tag:ball"
[thing.tor]
match = "name:tor"
[state]
score = "0..999"
[message.throw]
from = "client"
args = ["direction"]
rate = 30
[message.shoot]
from = "client"
args = ["position", "direction"]
[message.cheer]
args = ["text", "player", "entity"]
"#;
const SCENE: &str = r#"
[camera]
pos = [0, 2, 0]
[[entity]]
pos = [0, -0.5, 0]
collider = { shape = "box", size = [60, 0.5, 60] }
[[entity]]
name = "tor"
pos = [0, 1, -20]
collider = { shape = "box", size = [2, 1, 0.2] }
[[entity]]
name = "kiste"
pos = [5, 1, -20]
tags = ["ball"]
collider = { shape = "box", size = [0.5, 0.5, 0.5] }
"#;
const SCRIPT: &str = r#"
net = require("skald/net")
log = {}
net.on("join", function(p)
    p.figure = world:spawn({ character = "mensch", pos = v3(p.id * 10, 0, 0), tags = { "player" } })
    p.figure.net.health = 100
    p.figure.net.team = if p.id % 2 == 0 then "blue" else "red"
    table.insert(log, "join " .. p.name)
end)
net.on("leave", function(p, why) table.insert(log, "leave " .. p.name .. " " .. why) end)
net.on("lost", function(p) table.insert(log, "lost " .. p.name) end)
net.on("back", function(p) table.insert(log, "back " .. p.name) end)
net.on("closed", function(why) table.insert(log, "closed " .. why) end)
net.on("state", function(name, new, old) table.insert(log, `{name} {old} {new}`) end)
hurt = 0
net.on("field", function(e, name, new) if name == "health" and net.me and e == net.me.figure then hurt = new end end)
net.on("cheer", function(p, text, who, e) table.insert(log, `{text} {who and who.id} {e and e.name}`) end)
net.move(function(e, input, dt)
    e.vel = v3(input.x, 0, -input.y) * 5
    e.net.cooldown = math.max(0, e.net.cooldown - dt)
    if input:pressed("jump") and e.grounded and e.net.cooldown == 0 then
        e.jump = 6
        e.net.cooldown = 0.5
    end
end)
net.on("throw", function(p, dir)
    if not p.figure then return end
    local b = world:spawn({ pos = p.figure.pos + UP * 2, tags = { "ball" }, mass = 1,
        collider = { shape = "sphere", size = { 0.2 } } })
    b:push(dir * 8)
    net.state.score += 1
end)
hits = {}
net.on("shoot", function(p, from, dir)
    local now = net.ray(from, dir, 50, p.figure)
    net.rewind(p, function()
        local h = net.ray(from, dir, 50, p.figure)
        table.insert(hits, { then_ = h and h.figure and true or false, now = now and now.figure and true or false })
        local o = net.players[2].figure.pos + UP - from
        table.insert(log, string.format("%.3f s, %.2f m off", p.ago, vector.magnitude(o - dir * vector.dot(o, dir))))
    end)
end)
function balls() return #world:all("ball") end
"#;
/// Läuft im Kreis, springt und wirft
const BOT: &str = r#"
return function()
    local a = time.now * 1.3 + (net.me and net.me.id or 0)
    return { x = math.sin(a), y = math.cos(a), jump = math.floor(time.now * 1.5) % 3 == 0 }
end
"#;

fn world(name: &str) -> Assets {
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
fn world_of(name: &str, files: &[(&str, &str)]) -> Assets {
    let who = "model = \"mensch\"\nanims = \"a\"\nidle = \"steht\"\nradius = 0.3\nheight = 1.8\naccel = 60\n";
    let pose = "[steht]\nloop = true\nkey = [{ t = 0, hips = [0, -0.02, 0] }, { t = 2 }]\n";
    let own = [("characters/mensch.toml", who), ("anims/a.toml", pose)];
    let mut a = hilfe::game(name, &[files, &own].concat());
    let mut m = MeshInfo::default();
    m.bones = mensch::bones();
    a.models.insert("mensch".into(), Arc::new(m));
    a
}
fn opts(players: usize, loss: f64, delay: u64, bot: bool) -> PartyOpts {
    PartyOpts {
        scene: "s".into(),
        players,
        watchers: 0,
        quality: Quality { loss, delay: delay * MS, jitter: delay * MS / 10, ..Default::default() },
        seed: 5,
        bot: bot.then(|| "kreis".into()),
    }
}
fn run(p: &mut Party, a: &Assets, secs: f32) {
    for _ in 0..(secs * 60.0) as usize {
        p.step(a).unwrap();
    }
}
fn say(m: &mut Member, code: &str) -> String {
    m.game.eval(code).unwrap_or_else(|e| panic!("{code}: {e:#}"))
}

#[test]
fn figures_move_alike_everywhere() {
    let a = world("netz_gleich");
    let mut p = Party::new(&a, &opts(4, 0.05, 80, true)).unwrap();
    run(&mut p, &a, 3.0);
    assert!(p.ready(), "{:?}", p.lost());
    assert_eq!(say(&mut p.host, "return #net.players, #world:all('player')"), "4 4");
    run(&mut p, &a, 20.0);
    assert_eq!(p.lost(), None);
    let r = p.report();
    println!("{r:#}");
    for g in r["players"].as_array().unwrap() {
        let get = |k: &str| g[k].as_f64().unwrap();
        // Die eigene Figur rechnet dasselbe wie der Server und braucht fast nie eine Berichtigung
        assert!(get("corrections") < 12.0, "{g}");
        assert!(g["others_off_m"]["mean"].as_f64().unwrap() < 0.05, "{g}");
        assert!(g["others_off_m"]["worst"].as_f64().unwrap() < 0.6, "{g}");
        assert!((60.0..140.0).contains(&get("ping_ms")), "{g}");
        assert!(get("received_kb_per_s") < 12.0, "{g}");
    }
    for k in 0..4 {
        assert_eq!(say(&mut p.guests[k], "return #world:all('player'), net.me.id"), format!("4 {}", k + 1));
        assert_eq!(say(&mut p.guests[k], "return net.me.figure.net.team"), ["red", "blue"][k % 2]);
    }
}
#[test]
fn everybody_hears_and_sees_what_happened() {
    let a = world("netz_sicht");
    let mut p = Party::new(&a, &opts(2, 0.03, 60, false)).unwrap();
    run(&mut p, &a, 2.0);
    for _ in 0..3 {
        say(&mut p.guests[0], "net.send('throw', v3(0, 0.3, -1))");
        run(&mut p, &a, 0.2);
    }
    say(
        &mut p.host,
        "world:find('tor').pos += UP * 3; world:find('kiste'):remove(); net.players[2].figure.net.health = 40",
    );
    say(&mut p.host, "net.send('cheer', 'yes', net.players[2], world:find('tor'))");
    run(&mut p, &a, 2.0);
    // Wer jetzt erst kommt, findet alles so vor, wie es ist
    p.enter(&a, &opts(3, 0.03, 60, false), 2).unwrap();
    run(&mut p, &a, 3.0);
    for g in &mut p.guests {
        assert_eq!(say(g, "return balls(), net.state.score, #net.players"), "3 3 3");
        assert_eq!(say(g, "return world:find('kiste') == nil, math.round(world:find('tor').pos.y)"), "true 4");
        assert_eq!(say(g, "return net.players[2].figure.net.health"), "40");
    }
    let log = |g: &mut Member| say(g, "return table.concat(log, ', ')");
    assert_eq!(log(&mut p.guests[0]), "score 0 1, score 1 2, score 2 3, yes 2 tor");
    assert_eq!(say(&mut p.guests[1], "return hurt"), "40");
    // Alles liegt dort, wo es beim Server liegt
    let at = "local s = {}; for _, b in world:all('ball') do table.insert(s, string.format('%.1f', b.pos.z)) end; \
              table.sort(s); return table.concat(s, ' ')";
    let (h, g) = (say(&mut p.host, at), say(&mut p.guests[2], at));
    let far = |t: &str| t.split(' ').map(|n| n.parse::<f32>().unwrap()).collect::<Vec<_>>();
    // Manche rollen noch, und der Mitspieler sieht sie etwas später
    assert!(far(&h).iter().zip(&far(&g)).all(|(a, b)| (a - b).abs() < 0.4), "{h} {g}");
    // Zu oft oder falsch: kommt nicht an und wirft niemanden sofort hinaus
    assert!(p.guests[0].game.eval("net.send('throw', 'up')").unwrap_err().to_string().contains("argument 1"));
    assert!(p.guests[0].game.eval("net.send('cheer', 'a')").unwrap_err().to_string().contains("only the server"));
    assert!(p.guests[0].game.eval("net.state.points = 1").unwrap_err().to_string().contains("score"));
}
#[test]
fn shots_hit_what_the_shooter_saw() {
    let a = world("netz_schuss");
    let mut p = Party::new(&a, &opts(2, 0.0, 120, false)).unwrap();
    run(&mut p, &a, 2.0);
    // Der andere rennt quer vorbei, hin und her
    let run_by = "net.move(function(e) \
                  e.vel = if e.net.team == 'blue' then v3(0, 0, math.sin(time.now * 2) * 6) else v3() end)";
    say(&mut p.host, run_by);
    run(&mut p, &a, 1.5);
    for _ in 0..5 {
        let shoot = "local m, o = net.me.figure.pos + UP, net.players[2].figure.pos + UP; \
                     net.send('shoot', m, vector.normalize(o - m))";
        say(&mut p.guests[0], shoot);
        run(&mut p, &a, 0.4);
    }
    let r = say(
        &mut p.host,
        "local a, b = 0, 0; for _, h in hits do if h.then_ then a += 1 end if h.now then b += 1 end end \
                              return #hits, a, b",
    );
    let n: Vec<u32> = r.split(' ').map(|n| n.parse().unwrap()).collect();
    let how = say(&mut p.host, "return table.concat(log, ', ')");
    assert_eq!((n[0], n[1]), (5, 5), "{r}: {how}");
    assert!(n[2] < 5, "without looking back they hit as well: {r}");
}
#[test]
fn lines_break_and_come_back() {
    let a = world("netz_weg");
    let mut p = Party::new(&a, &opts(2, 0.0, 50, true)).unwrap();
    run(&mut p, &a, 2.0);
    let at = p.guests[0].at;
    p.air.set(at, Quality { loss: 1.0, ..Default::default() });
    run(&mut p, &a, 8.0);
    assert_eq!(say(&mut p.host, "return net.players[1].here, #world:all('player')"), "false 2");
    p.air.set(at, Quality::default());
    run(&mut p, &a, 4.0);
    assert_eq!(p.lost(), None);
    assert_eq!(say(&mut p.host, "return net.players[1].here, #world:all('player')"), "true 2");
    assert_eq!(say(&mut p.guests[0], "return #world:all('player'), net.me.figure ~= nil, net.me.id"), "2 true 1");
    // Zu lange weg: Der Platz ist frei, die Figur auch
    p.air.set(at, Quality { loss: 1.0, ..Default::default() });
    run(&mut p, &a, 30.0);
    assert_eq!(say(&mut p.host, "return #net.players, #world:all('player')"), "1 1");
    let log = say(&mut p.host, "return table.concat(log, ', ')");
    assert_eq!(
        log,
        "join Player 1, join Player 2, lost Player 1, back Player 1, lost Player 1, leave Player 1 timeout"
    );
    let own = say(&mut p.guests[0], "return net.online, net.server, log[#log], net.me.figure ~= nil");
    assert_eq!(own, "false true closed timeout true");
}
#[test]
fn scenes_change_and_the_host_leaves() {
    let a = world("netz_szene");
    let mut p = Party::new(&a, &opts(3, 0.02, 40, true)).unwrap();
    run(&mut p, &a, 2.0);
    say(&mut p.guests[0], "world:load('zwei')");
    run(&mut p, &a, 0.5);
    assert_eq!(p.guests[0].game.world.borrow().scene_name, "s");
    say(&mut p.host, "world:load('zwei')");
    run(&mut p, &a, 2.0);
    for g in &mut p.guests {
        assert_eq!(g.game.world.borrow().scene_name, "zwei");
        assert_eq!(say(g, "return #world:all('player'), net.me.figure ~= nil"), "3 true");
    }
    say(&mut p.host, "net.kick(net.players[2], 'enough')");
    run(&mut p, &a, 1.0);
    assert_eq!(say(&mut p.guests[1], "return log[#log], net.online"), "closed kicked: enough false");
    assert_eq!(say(&mut p.guests[0], "return #net.players, #world:all('player')"), "2 2");
    say(&mut p.host, "net.leave()");
    run(&mut p, &a, 1.0);
    assert_eq!(say(&mut p.guests[0], "return log[#log], net.server, #world:all('player')"), "closed host left true 1");
    // Es geht allein weiter
    run(&mut p, &a, 1.0);
}
