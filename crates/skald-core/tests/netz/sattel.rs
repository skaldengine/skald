//! Reiten in einem Spiel mit Server: Die Figur des Spielers ist sein Pferd. Es gehorcht sofort, und alle sehen, wer
//! darauf sitzt.
use super::{Party, hilfe::pferd, opts, run, say, world_of};

const NET: &str = r#"
players = 4
[thing.figur]
match = "tag:player"
"#;
const SCENE: &str = r#"
preload = ["pferd"]
[camera]
pos = [0, 2, 0]
[[entity]]
pos = [0, -0.5, 0]
collider = { shape = "box", size = [400, 0.5, 400] }
"#;
const SCRIPT: &str = r#"
net = require("skald/net")
mount = require("skald/mount")
net.on("join", function(p)
    local at = v3(p.id * 30 - 60, 0, 0)
    local man = world:spawn({ character = "mensch", pos = at + v3(-1.4, 0, 0), tags = { "player" } })
    p.figure = world:spawn({ character = "pferd", pos = at, tags = { "player" } })
    man:mount(p.figure, 0)
end)
local function of(e)
    local h = mount.of(e)
    if not h then
        h = mount.new(e)
        net.keep(e, h.s)
    end
    return h
end
net.move(function(e, input, dt)
    of(e):go(v3(input.x, 0, -input.y), dt, { sprint = input:down("sprint"), jump = input:pressed("jump") })
end)
function rider(k)
    local r = net.players[k].figure.rider
    return r ~= nil and r.mounted == net.players[k].figure and r.seated == 1
end
"#;
/// Reitet in Bögen, mal im Trab, mal im Galopp
const BOT: &str = r#"
return function()
    local a = time.now * 0.7 + (net.me and net.me.id or 0)
    return { x = math.sin(a), y = math.cos(a), sprint = math.floor(time.now / 4) % 2 == 1 }
end
"#;

#[test]
fn a_horse_answers_at_once_and_everybody_sees_the_rider() {
    let files = [
        ("net.toml", NET),
        ("scenes/s.toml", SCENE),
        ("scripts/s.luau", SCRIPT),
        ("bots/kreis.luau", BOT),
        ("characters/pferd.toml", pferd::WHO),
        ("anims/pferd.toml", pferd::REST),
    ];
    let mut a = world_of("netz_sattel", &files);
    pferd::bring(&mut a);
    let mut p = Party::new(&a, &opts(2, 0.03, 80, true)).unwrap();
    run(&mut p, &a, 16.0);
    assert!(p.ready(), "{:?}", p.lost());
    let r = p.report();
    println!("{r:#}");
    for g in r["players"].as_array().unwrap() {
        assert!(g["corrections"].as_f64().unwrap() < 40.0 && g["corrected_m"].as_f64().unwrap() < 3.0, "{g}");
        assert!(g["others_off_m"]["mean"].as_f64().unwrap() < 0.2, "{g}");
    }
    for g in &mut p.guests {
        assert_eq!(say(g, "return rider(1), rider(2)"), "true true");
    }
    p.guests.iter_mut().for_each(|g| g.game.set_bot(&a, None).unwrap());
    run(&mut p, &a, 5.0);
    for k in 0..2 {
        let at = format!("return net.players[{}].figure.pos.x", k + 1);
        let [there, here] = [&mut p.host, &mut p.guests[k]].map(|m| say(m, &at).parse::<f32>().unwrap());
        assert!((there - here).abs() < 0.2, "{there} {here}");
    }
    // Abgeworfen: Auch die anderen sehen ihn liegen und dann wieder stehen
    say(&mut p.host, "local h = mount.of(net.players[1].figure); man = h.e.rider; h:throw({ rise = 0.5 })");
    run(&mut p, &a, 1.0);
    for g in &mut p.guests {
        assert_eq!(say(g, "return rider(1), rider(2)"), "false true");
    }
}
