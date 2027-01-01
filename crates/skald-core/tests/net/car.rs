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
name = "wall"
pos = [0, 1, -60]
collider = { shape = "box", size = [400, 1, 0.5] }
"#;
const SCRIPT: &str = r#"
net = require("skald/net")
drive = require("@cars")
net.on("join", function(p)
    p.figure = world:spawn({ car = "gt", pos = v3(p.id * 30 - 60, 0, 0), tags = { "car" } })
    p.figure.car.held = true
end)
net.move(function(e, input, dt) drive.pedals(e.car, input, dt) end)
function go(stop) for _, p in net.players do p.figure.car.held = stop == true end end
"#;
const BOT: &str = r#"
return function()
    return { x = math.sin(time.now * 1.7) * 0.4, y = 1 }
end
"#;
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
        ("bots/circle.luau", BOT),
        ("bots/brake.luau", BRAKE),
    ];
    let a = world_of("net_car", &files);
    let mut p = Party::new(&a, &opts(2, 0.03, 80, true)).unwrap();
    run(&mut p, &a, 3.0);
    let still = say(&mut p.guests[0], "return net.me.figure.car.kmh < 1, net.me.figure.car.held");
    assert_eq!(still, "true true");
    say(&mut p.host, "go()");
    run(&mut p, &a, 2.0);
    let speed = |m: &mut super::Member, code: &str| say(m, code).parse::<f32>().unwrap();
    assert!(speed(&mut p.guests[0], "return net.me.figure.car.kmh") > 25.0);
    run(&mut p, &a, 8.0);
    let r = p.report();
    println!("{r:#}");
    for g in r["players"].as_array().unwrap() {
        assert!(g["corrected_m"].as_f64().unwrap() < 6.0 && g["corrections"].as_f64().unwrap() < 90.0, "{g}");
    }
    p.guests.iter_mut().for_each(|g| g.game.set_bot(&a, Some("brake")).unwrap());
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

const WHEELS: &str = r#"
net = require("skald/net")
net.on("join", function(p)
    p.figure = world:spawn({ car = "gt", pos = v3(p.id * 30 - 60, 0, 0), tags = { "car" } })
end)
net.move(function(e, input)
    e.car.throttle = 0.3
    e.car.steer = input.steer or 0
end)
function tick()
    if mine and input.steer then mine.car.throttle, mine.car.steer = 0.3, input.steer end
    if theirs then theirs.car.throttle, theirs.car.steer = 0.3, net.players[1].input.steer or 0 end
end
function feels(e)
    local f = input.wheel_force
    return f ~= nil and math.abs(f.torque - e.car.wheel_force.torque) < 0.001
end
"#;
const LEFT: &str = "return function() return { steering = { turn = -40 } } end";
const RIGHT: &str = "return function() return { steering = { turn = 70 } } end";

#[test]
fn two_wheels_at_two_computers_feel_only_their_own_car() {
    let files = [
        ("net.toml", NET),
        ("scenes/s.toml", SCENE),
        ("scripts/s.luau", WHEELS),
        ("bots/left.luau", LEFT),
        ("bots/right.luau", RIGHT),
    ];
    let a = world_of("net_wheels", &files);
    let mut p = Party::new(&a, &opts(1, 0.0, 40, false)).unwrap();
    run(&mut p, &a, 2.0);
    p.guests[0].game.set_bot(&a, Some("left")).unwrap();
    p.host.game.set_bot(&a, Some("right")).unwrap();
    say(&mut p.host, "mine = world:spawn({ car = 'gt', pos = v3(40, 0, 0) })");
    run(&mut p, &a, 2.0);
    assert_eq!(say(&mut p.host, "return feels(mine), net.players[1].figure.car.direct"), "true true");
    assert_eq!(say(&mut p.guests[0], "return feels(net.me.figure), net.me.figure.car.direct"), "true true");
    say(&mut p.host, "mine = nil");
    for bot in ["right", "left"] {
        p.host.game.set_bot(&a, Some(bot)).unwrap();
        for _ in 0..60 {
            p.step(&a).unwrap();
            assert_eq!(say(&mut p.host, "return input.steer ~= nil, input.wheel_force"), "true nil", "{bot}");
        }
        say(&mut p.host, "theirs = theirs or world:spawn({ car = 'gt', pos = v3(40, 0, 40) })");
    }
}

#[test]
fn with_rollback_everybody_agrees_whose_wheel_steers_directly() {
    let net = NET.replacen("players", "model = \"rollback\"\nplayers", 1);
    let files = [
        ("net.toml", &net[..]),
        ("scenes/s.toml", SCENE),
        ("scripts/s.luau", WHEELS),
        ("bots/left.luau", LEFT),
        ("bots/right.luau", RIGHT),
    ];
    let a = world_of("roll_wheels", &files);
    let mut p = Party::new(&a, &opts(3, 0.03, 60, false)).unwrap();
    for (k, bot) in ["left", "right"].into_iter().enumerate() {
        p.guests[k].game.set_bot(&a, Some(bot)).unwrap();
    }
    run(&mut p, &a, 4.0);
    let direct = "local t = {} for _, p in net.players do table.insert(t, tostring(p.figure.car.direct)) end \
                  return table.concat(t, ' '), input.wheel_force ~= nil";
    assert_eq!(say(&mut p.host, direct), "true true false false");
    for (g, feels) in p.guests.iter_mut().zip([true, true, false]) {
        assert_eq!(say(g, direct), format!("true true false {feels}"));
    }
    for g in p.report()["players"].as_array().unwrap() {
        assert_eq!(g["desyncs"].as_f64(), Some(0.0), "{g}");
    }
}
