use super::support::Yard;
use skald_core::tally;

const WALL: &str = "[[entity]]\nname = \"wall\"\nmodel = \"wall\"\npos = [0, 0, -3]\n\
                    collider = { shape = \"box\", size = [2, 1, 0.15], offset = [0, 1, 0] }\n";

#[test]
fn a_blast_asks_only_what_stands_near() {
    let mut y = Yard::new("spare_blast", WALL);
    y.eval("for k = 1, 300 do world:spawn({ model = 'wall', pos = v3(k * 30, 0, 0) }) end");
    y.run(0.1);
    let asked = tally::count("asked whether a blast breaks it", || {
        y.eval("world:blast({ pos = v3(0, 1, -2.5), radius = 4, power = 4000 })");
    });
    assert!((1..5).contains(&asked), "{asked} things were asked");
    assert_eq!(y.eval("return world:find('wall').broken"), "true");
}

const CROWD: &str = "crowd = require('skald/crowd') crowd.linse = 0
function walker(k)
    local s = { pos = v3(k % 20 * 1.1, 0, k // 20 * 1.1), yaw = k * 37 % 360, vel = v3(), alive = true }
    local get = function(_, name) if name == 'pos' then asked += 1 end return s[name] end
    return setmetatable({}, { __index = get, __newindex = function(_, name, v) s[name] = v end })
end
function march(cell)
    crowd.list, crowd.cell, asked = {}, cell, 0
    for k = 0, 199 do
        local e = walker(k)
        local way = v3(k % 2 * 40 - 20, 0, k % 3 * 20 - 20)
        crowd.walk(e, { points = { e.pos, e.pos + way }, side = 0, speed = 1 + k % 5 * 0.2 })
    end
    asked = 0
    for _ = 1, 60 do
        crowd.update(1 / 60)
        for _, w in crowd.list do w.e.pos += w.e.vel / 60 end
    end
    local out = {}
    for k, w in crowd.list do out[k] = tostring(w.e.pos) .. ' ' .. w.e.yaw end
    return table.concat(out, ';')
end";

#[test]
fn a_crowd_asks_where_everybody_is_once_and_walks_as_before() {
    let mut y = Yard::new("spare_crowd", "");
    y.eval(CROWD);
    assert_eq!(y.eval("near = march(2.6) return near == march(1e6)"), "true");
    y.eval("march(2.6)");
    let asked = y.num("asked / 60 / 200");
    assert!(asked <= 4.0, "{asked} times for each walker and step");
}

fn parked(n: usize) -> String {
    let one = |k: usize| {
        let (x, z) = (k as i32 % 8 * 8 - 28, k as i32 / 8 * 8 - 28);
        format!("[[entity]]\nname = \"c{k}\"\ncar = \"gt\"\npos = [{x}, 0.05, {z}]\n")
    };
    (0..n).map(one).collect()
}

#[test]
fn parked_cars_rest_and_whoever_steps_on_the_gas_drives() {
    let mut y = Yard::new("spare_cars", &parked(32));
    y.run(5.0);
    y.eval("was = {} for k = 0, 31 do was[k] = world:find('c' .. k).pos end");
    let ((), all) = tally::during(|| y.frames(62, 1.0 / 60.0));
    assert_eq!(all.get("a car drives on"), Some(&64), "each of 32 cars looks twice in 62 steps, {all:?}");
    assert!(all["thing touched"] < 62 * 32 * 3, "{all:?}");
    y.eval("far = 0 for k = 0, 31 do far = math.max(far, vector.magnitude(world:find('c' .. k).pos - was[k])) end");
    let far = y.num("far * 1e6");
    assert!(far < 100.0, "a parked car moved by {far} micrometres");
    y.eval("world:find('c5').car.throttle = 1");
    let drives = tally::count("a car drives on", || y.frames(60, 1.0 / 60.0));
    assert!((60..200).contains(&drives), "{drives}");
    assert!(y.num("world:find('c5').car.speed") > 2.0);
}

#[test]
fn a_parked_car_falls_with_what_it_stood_on_and_moves_when_it_is_hit() {
    let deck = "[[entity]]\nname = \"deck\"\npos = [0, 1, 0]\ncollider = { shape = \"box\", size = [4, 0.5, 4] }\n\
                [[entity]]\nname = \"high\"\ncar = \"gt\"\npos = [0, 1.55, 0]\n\
                [[entity]]\nname = \"low\"\ncar = \"gt\"\npos = [20, 0.05, 0]\n\
                [[entity]]\nname = \"ram\"\ncar = \"gt\"\npos = [0, 0.05, 20]\n";
    let mut y = Yard::new("spare_deck", deck);
    y.run(4.0);
    assert!(y.num("world:find('high').pos.y") > 1.3);
    y.eval("world:find('deck'):remove()");
    y.run(1.5);
    assert!(y.num("world:find('high').pos.y") < 0.4);
    let x = y.num("world:find('low').pos.x");
    y.eval("world:find('ram').car:place(v3(12, 0.05, 0), -90, 9)");
    y.run(1.5);
    assert!(y.num("world:find('low').pos.x") > x + 0.2, "nothing happened when another car ran into it");
}
