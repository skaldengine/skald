//! Autos in einem Spiel mit Server: Das eigene fährt sofort los, und was es an Wänden erlebt, rechnen Server und
//! Mitspieler gleich.
use super::{Party, opts, run, say, world_of};

const NET: &str = r#"
players = 4
[thing.car]
match = "tag:car"
fields = { laps = "0..99" }
"#;
const SCENE: &str = r#"
preload = ["gt"]
[camera]
pos = [0, 2, 0]
[[entity]]
pos = [0, -0.5, 0]
collider = { shape = "box", size = [400, 0.5, 400] }
[[entity]]
name = "wand"
pos = [0, 1, -60]
collider = { shape = "box", size = [400, 1, 0.5] }
"#;
const SCRIPT: &str = r#"
net = require("skald/net")
drive = require("skald/drive")
net.on("join", function(p)
    p.figure = world:spawn({ car = "gt", pos = v3(p.id * 30 - 60, 0, 0), tags = { "car" } })
    p.figure.car.held = true
end)
net.move(function(e, input, dt) drive.pedals(e.car, input, dt) end)
function go(stop) for _, p in net.players do p.figure.car.held = stop == true end end
"#;
/// Gibt Gas und lenkt in Bögen auf die Wand zu
const BOT: &str = r#"
return function()
    return { x = math.sin(time.now * 1.7) * 0.4, y = 1 }
end
"#;
/// Bremst, bis es fast steht. Danach nicht weiter, sonst führe es rückwärts
const BRAKE: &str = r#"
return function()
    return { y = if net.me.figure.car.speed > 1 then -1 else 0 }
end
"#;

#[test]
fn the_own_car_answers_at_once_and_agrees_with_the_server() {
    let files = [
        ("net.toml", NET),
        ("scenes/s.toml", SCENE),
        ("scripts/s.luau", SCRIPT),
        ("bots/kreis.luau", BOT),
        ("bots/bremse.luau", BRAKE),
    ];
    let a = world_of("netz_wagen", &files);
    let mut p = Party::new(&a, &opts(2, 0.03, 80, true)).unwrap();
    run(&mut p, &a, 3.0);
    let still = say(&mut p.guests[0], "return net.me.figure.car.kmh < 1, net.me.figure.car.held");
    assert_eq!(still, "true true");
    // Der Start gehört dem Server
    say(&mut p.host, "go()");
    run(&mut p, &a, 2.0);
    let speed = |m: &mut super::Member, code: &str| say(m, code).parse::<f32>().unwrap();
    assert!(speed(&mut p.guests[0], "return net.me.figure.car.kmh") > 25.0);
    run(&mut p, &a, 8.0);
    // Beide standen inzwischen an der Wand oder fuhren an ihr entlang
    let r = p.report();
    println!("{r:#}");
    for g in r["players"].as_array().unwrap() {
        assert!(g["corrected_m"].as_f64().unwrap() < 6.0 && g["corrections"].as_f64().unwrap() < 90.0, "{g}");
    }
    // Der eigene Wagen ist dem Server um den Weg der Leitung voraus. Vergleichen lässt sich erst, wenn alle stehen
    p.guests.iter_mut().for_each(|g| g.game.set_bot(&a, Some("bremse")).unwrap());
    run(&mut p, &a, 6.0);
    say(&mut p.host, "go(true)");
    run(&mut p, &a, 3.0);
    for k in 0..2 {
        assert!(speed(&mut p.guests[k], "return net.me.figure.car.kmh").abs() < 1.0);
        let at = format!("return net.players[{}].figure.pos.x", k + 1);
        let (there, here) = (speed(&mut p.host, &at), speed(&mut p.guests[k], &at));
        assert!((there - here).abs() < 0.3, "{there} {here}");
        assert!(speed(&mut p.guests[k], "return net.me.figure.pos.z") > -60.0);
    }
}
