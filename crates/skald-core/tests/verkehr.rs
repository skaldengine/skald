//! Verkehr in der Welt: Autos auf ihren Spuren, vor einem Hindernis, beim Zusammenstoß und in fremder Hand.
mod hilfe;

use hilfe::{game, run};
use skald_core::script::Game;

/// Zwei Straßen über Kreuz auf einer Platte, mit einer Ampel in der Mitte
const SCENE: &str = r#"
preload = ["gt"]
[camera]
pos = [20, 30, 20]
target = [0, 0, 0]
[[entity]]
name = "floor"
pos = [0, -0.5, 0]
collider = { shape = "box", size = [400, 0.5, 400] }
[traffic]
count = 16
near = 150
[[traffic.car]]
car = "hatchback"
[[traffic.car]]
car = "truck"
share = 0.3
[[traffic.road]]
name = "we"
points = [[-300, 0, 0], [300, 0, 0]]
[[traffic.road]]
name = "ns"
points = [[0, 0, -300], [0, 0, 300]]
[[traffic.junction]]
name = "middle"
rule = "lights"
"#;
/// Was alle Prüfungen fragen
const ASK: &str = r#"
traffic = world:traffic()
function worst()
    local w = 0
    for _, e in traffic.cars do w = math.max(w, e.car.damage) end
    return w
end
function off()
    local w = 0
    for _, e in traffic.cars do
        local l = traffic:lane(e.pos, e.car.forward)
        if l then w = math.max(w, l.away) end
    end
    return w
end
function fastest()
    local v = 0
    for _, e in traffic.cars do v = math.max(v, e.car.speed) end
    return v
end
"#;
fn world(name: &str, script: &str) -> (skald_core::assets::Assets, Game) {
    let script = format!("{ASK}{script}");
    let a = game(name, &[("scenes/s.toml", SCENE), ("scripts/s.luau", &script)]);
    let g = Game::new(&a, "s", Default::default()).unwrap();
    (a, g)
}
fn get(g: &mut Game, s: &str) -> f32 {
    g.eval(s).unwrap().parse().unwrap()
}

#[test]
fn cars_keep_to_their_lanes_and_away_from_each_other() {
    let (a, mut g) = world("verkehr", "");
    run(&mut g, &a, 5);
    assert_eq!(get(&mut g, "return traffic.count"), 16.0);
    assert_eq!(g.eval("return traffic.junctions[1].name, traffic.junctions[1].rule").unwrap(), "middle lights");
    assert!(get(&mut g, "return #traffic.cars") >= 4.0, "nobody is near the camera");
    let mut fast = 0.0f32;
    for _ in 0..40 {
        run(&mut g, &a, 60);
        fast = fast.max(get(&mut g, "return fastest()"));
        let off = get(&mut g, "return off()");
        // An der Kreuzung liegt die nächste Spur ein paar Meter weit weg
        assert!(off < 9.0, "{off} m from the nearest lane");
    }
    assert!(fast > 8.0, "{fast}");
    assert_eq!(get(&mut g, "return worst()"), 0.0, "somebody crashed");
}

/// Ein parkendes Auto auf der Spur: Alle warten oder fahren vorbei, keiner fährt auf
#[test]
fn a_parked_car_is_passed_and_not_hit() {
    let script = r#"
        local l = traffic:lane(v3(-60, 0, 2), v3(1, 0, 0))
        traffic:clear(l.pos, 25)
        parked = world:spawn({ name = "parked", car = "gt", pos = l.pos + v3(0, 0.05, 0), rot = { l.yaw, 0, 0 } })
        parked.car.held = true
        start, most = l.pos, 0
        function tick()
            for _, e in traffic.cars do
                local d = e.pos - start
                if e.car.forward.x > 0.9 and math.abs(d.z) < 6 and d.x > 8 and d.x < 30 then most += 1 end
            end
        end
    "#;
    let (a, mut g) = world("parken", script);
    run(&mut g, &a, 60 * 60);
    assert_eq!(get(&mut g, "return parked.car.damage"), 0.0);
    assert!(get(&mut g, "return vector.magnitude(parked.pos - start)") < 0.3);
    assert_eq!(get(&mut g, "return worst()"), 0.0);
    assert!(get(&mut g, "return most") > 0.0, "nobody got past it");
}

/// Wer in eines hineinrast, trifft ein echtes Auto. Danach sind es immer noch so viele
#[test]
fn a_crash_is_a_real_one() {
    let script = r#"
        gt = world:spawn({ name = "gt", car = "gt", pos = v3(60, 0.05, 60) })
        on("crash", function(e) if e.who == gt or e.with == gt then hits = (hits or 0) + 1 end end)
        function ram()
            local best, far = nil, 1e9
            for _, e in traffic.cars do
                local d = vector.magnitude(e.pos - gt.pos)
                local far_out = vector.magnitude(e.pos) > 25
                if e.car.make == "hatchback" and d < far and far_out then best, far = e, d end
            end
            victim = best
            local p = best.pos - best.car.forward * 9
            gt.car:place(p, math.deg(math.atan2(-best.car.forward.x, -best.car.forward.z)), best.car.speed + 16)
        end
    "#;
    let (a, mut g) = world("rammen", script);
    run(&mut g, &a, 60 * 4);
    g.eval("ram()").unwrap();
    run(&mut g, &a, 90);
    assert!(get(&mut g, "return hits or 0") > 0.0, "it drove through it");
    assert!(get(&mut g, "return victim.car.damage") > 0.0);
    run(&mut g, &a, 60 * 20);
    assert_eq!(get(&mut g, "return traffic.count"), 16.0);
}

/// Ein Weg um die Ecke, und ein Auto, das ab jetzt dem Skript gehört
#[test]
fn a_script_finds_its_way_and_takes_a_car() {
    let script = r#"
        way = traffic:route(v3(-150, 0, 1.75), v3(1.75, 0, -150), v3(1, 0, 0))
        function take()
            mine = traffic.cars[1]
            local got = traffic:take(mine)
            return got, traffic:take(mine), table.find(mine.tags, "traffic") ~= nil
        end
        function there() return table.find(traffic.cars, mine) ~= nil end
    "#;
    let (a, mut g) = world("nehmen", script);
    run(&mut g, &a, 5);
    assert_eq!(g.eval("return #way > 10, math.abs(way[#way].z + 150) < 6").unwrap(), "true true");
    assert_eq!(g.eval("return take()").unwrap(), "true false false");
    run(&mut g, &a, 60 * 3);
    assert_eq!(g.eval("return there(), mine.car ~= nil, traffic.count").unwrap(), "false true 16");
    // Rot, Grün und wieder von vorn: Quer dazu ist es nie dasselbe Grün
    let both = "local a, b = traffic:light(v3(-20, 0, 2), v3(1, 0, 0)), traffic:light(v3(-2, 0, -20), v3(0, 0, 1)) \
                return a == \"green\" and b == \"green\"";
    for t in 0..40 {
        g.eval(&format!("traffic.clock = {t}")).unwrap();
        assert_eq!(g.eval(both).unwrap(), "false", "{t} s");
    }
}
