//! Ein Rennen über das Netz: Autos werden wie alles andere zurückgespult und neu gerechnet. Wer spät kommt, übernimmt ein
//! Auto des Computers, für wen geht, fährt der Computer.
use super::{Party, opts, run, say, world_of};

const NET: &str = r#"
model = "rollback"
players = 4
[thing.car]
match = "tag:car"
"#;
const SCENE: &str = r#"
track = "ring"
preload = ["gt"]
[camera]
pos = [0, 2, 0]
[[entity]]
pos = [0, -0.5, 0]
collider = { shape = "box", size = [400, 0.5, 400] }
"#;
const RING: &str = r#"
width = 12
points = """
0 0
0 -150
60 -220
160 -220
220 -150
220 0
160 70
60 70
"""
[grid]
slots = 6
"#;
const SCRIPT: &str = r#"
net = require("skald/net")
race = require("skald/race")
online = require("skald/race/online")
online.start({ car = "gt", cars = 5, wait = 2, laps = 9 })
function places()
    local t = {}
    for _, p in race.order() do
        table.insert(t, string.format("%s %.3f", p.car.name, p.car.car.total))
    end
    return table.concat(t, ", ")
end
-- Rechner sind verschieden weit: Verglichen wird, was jeder im selben Schritt gesehen hat
step, seen = 0, {}
function tick()
    step += 1
    seen[step] = places()
    seen[step - 120] = nil
end
"#;
const BOT: &str = r#"
return function()
    local k = if net.me then net.me.id else 0
    return { x = math.sin(time.now * 2.3 + k) * 0.2, y = 1 }
end
"#;

#[test]
fn a_race_is_the_same_for_everybody() {
    let files = [
        ("net.toml", NET),
        ("scenes/s.toml", SCENE),
        ("tracks/ring.toml", RING),
        ("scripts/s.luau", SCRIPT),
        ("bots/kreis.luau", BOT),
    ];
    let a = world_of("roll_rennen", &files);
    let mut p = Party::new(&a, &opts(3, 0.03, 60, true)).unwrap();
    run(&mut p, &a, 14.0);
    assert_eq!(say(&mut p.host, "return race.state, #race.players, #race.order()"), "racing 3 5");
    // Einer kommt mitten im Rennen: Es bleiben fünf Autos
    p.enter(&a, &opts(4, 0.03, 60, true), 3).unwrap();
    run(&mut p, &a, 8.0);
    assert_eq!(say(&mut p.host, "return race.state, #race.players, #race.order()"), "racing 4 5");
    let r = p.report();
    println!("{r:#}");
    for g in r["players"].as_array().unwrap() {
        assert!(g["desyncs"].as_f64() == Some(0.0) && g["steps_computed_again"].as_f64() > Some(50.0), "{g}");
    }
    p.guests.iter_mut().for_each(|g| g.game.set_bot(&a, None).unwrap());
    run(&mut p, &a, 3.0);
    let far: f64 = say(&mut p.host, "return step").parse().unwrap();
    for g in &mut p.guests {
        let own: f64 = say(g, "return step").parse().unwrap();
        assert!((far - own).abs() < 60.0, "{own} steps instead of {far}");
        let ask = format!("return seen[{}]", far.min(own));
        assert_eq!(say(g, &ask), say(&mut p.host, &ask), "at step {}", far.min(own));
    }
}
