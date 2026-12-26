use super::{Play, life::PROBE};
use skald_core::{input::Input, script::Game};

const SAY: &str = "local S = component({ n = 0, to = may(\"object\"), all = may(\"objects\") })\n\
function S:hurt(x) self.n += x print(`{self.object.path} {self.n}`) end\n\
function S:start()\n    self:listen(\"won\", function(e) print(`{self.object.path} heard {e.by}`) end)\nend\nreturn S\n";
const START: &str = r#"
    car = world:spawn({ name = "car", pos = v3(10, 0, 0), rot = { 90, 0, 0 }, scale = 2 })
    lamp = world:spawn({ parent = car, name = "lamp", pos = v3(0, 0, -1), light = { power = 4, range = 6 } })
    glass = world:spawn({ parent = lamp, name = "glass", pos = v3(0, 1, 0) })
    function near(a, b) return vector.magnitude(a - b) < 0.001 end
"#;

fn play(name: &str) -> Play {
    let mut p = Play::new(name, &[("scripts/components/say.luau", SAY), ("scripts/components/probe.luau", PROBE)]);
    p.eval(START);
    p
}
fn yes(p: &mut Play, all: &[&str]) {
    for code in all {
        assert_eq!(p.eval(&format!("return {code}")), "true", "{code}");
    }
}

#[test]
fn spawn_find_and_paths() {
    let mut p = play("obj_find");
    yes(
        &mut p,
        &[
            "car.path == 'car' and lamp.path == 'car/lamp' and glass.path == 'car/lamp/glass'",
            "lamp.name == 'lamp' and lamp.parent == car and car.parent == nil",
            "#car.children == 1 and car.children[1] == lamp",
            "car:find('lamp') == lamp and car:find('lamp/glass') == glass and car:find('glass') == glass",
            "car:find('none') == nil and lamp:find('car') == nil",
            "world:find('glass') == glass and world:find('lamp/glass') == glass and world:find('car/lamp') == lamp",
        ],
    );
    p.eval("lamp.name = 'light'");
    yes(&mut p, &["glass.path == 'car/light/glass' and car:find('light') == lamp"]);
    assert!(p.error("lamp.name = 'a/b'").contains("/ separates parent and child"));
}
#[test]
fn of_several_with_one_name_the_nearest_to_the_top_is_found() {
    let mut p = play("same_name");
    p.eval(
        "house = world:spawn({ name = 'house' })\n\
         room = world:spawn({ parent = house, name = 'room' })\n\
         deep = world:spawn({ parent = room, name = 'gate' })\n\
         first = world:spawn({ parent = house, name = 'gate' })\n\
         yard = world:spawn({ name = 'yard' })\n\
         second = world:spawn({ parent = yard, name = 'gate' })",
    );
    yes(
        &mut p,
        &[
            "world:find('gate') == first and house:find('gate') == first and room:find('gate') == deep",
            "world:find('room/gate') == deep and world:find('yard/gate') == second and yard:find('gate') == second",
        ],
    );
    p.eval("first:remove()");
    yes(&mut p, &["world:find('gate') == second and house:find('gate') == deep"]);
    p.eval("top = world:spawn({ name = 'gate' })");
    yes(&mut p, &["world:find('gate') == top and world:find('/gate') == top"]);
}
#[test]
fn what_stands_in_a_group_answers_to_its_own_name() {
    let mut p = play("group");
    p.eval(
        "fleet = world:spawn({ name = 'fleet' })\n\
         car = world:spawn({ parent = fleet, name = 'van', pos = v3(0, 2, 0), body = { mass = 900 },\n\
             collider = { shape = 'box', size = { 0.9, 0.6, 2 } } })\n\
         for i, x in { -0.8, 0.8 } do\n\
             world:spawn({ parent = car, name = 'wheel' .. i, pos = v3(x, 0, 1), wheel = { radius = 0.35 } })\n\
         end\n\
         car:add('vehicle', { power = 2000 })",
    );
    yes(
        &mut p,
        &[
            "car.path == 'fleet/van' and world:near(car.pos, 1, 'van')[1] == car",
            "#world:near(car.pos, 1, 'an') == 0",
            "world:vehicle('van') ~= nil and world:vehicle('fleet/van') ~= nil and world:vehicle('fleet') == nil",
        ],
    );
}
#[test]
fn places_in_the_world_and_below_the_parent() {
    let mut p = play("obj_place");
    yes(
        &mut p,
        &[
            "near(lamp.pos, v3(8, 0, 0)) and near(lamp.local_pos, v3(0, 0, -1))",
            "near(glass.pos, v3(8, 2, 0))",
            "math.abs(lamp.yaw - 90) < 0.01 and math.abs(lamp.local_yaw) < 0.01",
            "lamp.scale == 1 and math.abs(lamp.world_scale - 2) < 0.001",
        ],
    );
    p.eval("lamp.pos = v3(10, 0, 4)");
    yes(
        &mut p,
        &["near(lamp.pos, v3(10, 0, 4))", "near(lamp.local_pos, v3(-2, 0, 0))", "near(glass.pos, v3(10, 2, 4))"],
    );
    p.eval("lamp.local_pos = v3(0, 1, 0)");
    yes(&mut p, &["near(lamp.pos, v3(10, 2, 0))"]);
    p.eval("lamp.yaw = 0");
    yes(&mut p, &["math.abs(lamp.yaw) < 0.01 and math.abs(lamp.local_yaw + 90) < 0.01"]);
    p.eval("lamp.local_yaw = 90");
    yes(&mut p, &["math.abs(math.abs(lamp.yaw) - 180) < 0.01"]);
    p.eval("lamp:rotate(0)");
    yes(&mut p, &["math.abs(lamp.yaw) < 0.01"]);
    p.eval("lamp:rotate_local(0)");
    yes(&mut p, &["math.abs(lamp.yaw - 90) < 0.01"]);
    p.eval("lamp.scale = 3");
    yes(&mut p, &["lamp.scale == 3 and math.abs(lamp.world_scale - 6) < 0.001"]);
    p.eval("car.pos = v3(0, 0, 0) car.yaw = 0");
    p.steps(1);
    yes(&mut p, &["near(lamp.pos, v3(0, 2, 0))", "near(glass.pos, v3(0, 8, 0))"]);
    assert!(p.error("lamp.world_scale = 2").contains("world_scale"));
}
#[test]
fn a_new_parent_keeps_the_place_and_hang_sets_it() {
    let mut p = play("obj_parent");
    p.eval("glass.parent = nil");
    yes(&mut p, &["glass.path == 'glass' and glass.parent == nil and near(glass.pos, v3(8, 2, 0))"]);
    p.eval("glass.parent = car");
    yes(&mut p, &["glass.path == 'car/glass' and near(glass.pos, v3(8, 2, 0))"]);
    p.eval("glass:hang(car, v3(0, 2, 0))");
    yes(&mut p, &["near(glass.pos, v3(10, 4, 0)) and near(glass.local_pos, v3(0, 2, 0))"]);
    assert!(p.error("car.parent = lamp").contains("car"), "nothing hangs below itself");
    p.eval("lamp.active = false glass.parent = lamp");
    yes(&mut p, &["glass.active and not lamp.active and car.active"]);
}
#[test]
fn removing_takes_everything_below() {
    let mut p = play("obj_remove");
    p.eval("car:remove()");
    yes(&mut p, &["not car.alive and not lamp.alive and not glass.alive", "world:find('glass') == nil"]);
}
#[test]
fn components_come_and_go() {
    let mut p = play("obj_components");
    yes(
        &mut p,
        &[
            "car:get('say') == nil and car:get('light') == nil",
            "lamp:get('light').power == 4 and lamp:get('light').object == lamp and lamp:get('light').active",
            "car:add('say', { n = 2 }).n == 2 and car:get('say').object == car",
            "car:get('game:say') == car:get('say')",
            "car:drop('say') and car:get('say') == nil and not car:drop('say')",
            "lamp:drop('light') and lamp:get('light') == nil",
            "lamp:add('light', { power = 9 }).power == 9",
            "car:add('light').object == car",
            "car:add('collider', { shape = 'box', size = { 1, 1, 1 } }).shape == 'box'",
            "car:add('body', { mass = 30 }).mass == 30 and car:get('collider').shape == 'box'",
            "car:drop('body') and car:get('body') == nil and car:get('collider') ~= nil",
            "car:add('camera', { fov = 40 }).fov == 40",
        ],
    );
    p.eval("lamp:get('light').power = 5 lamp:get('light').active = false");
    yes(&mut p, &["lamp:get('light').power == 5 and not lamp:get('light').active"]);
    p.eval("lamp:get('light').active = true");
    yes(&mut p, &["lamp:get('light').power == 5 and lamp:get('light').active"]);
    assert!(p.error("lamp:get('light').powr = 1").contains("did you mean 'power'"));
    assert!(p.error("lamp:get('light').power = 'much'").contains("power"));
}
#[test]
fn a_copy_is_whole_and_its_own() {
    let mut p = play("obj_copy");
    p.eval("car:add('say', { to = lamp, all = { 'lamp', 'glass' }, n = 3 }) glass:add('say')");
    p.eval("two = car:copy({ name = 'two', pos = v3(0, 0, 8), say = { n = 5 } })");
    yes(
        &mut p,
        &[
            "two ~= car and two.path == 'two' and near(two.pos, v3(0, 0, 8)) and near(car.pos, v3(10, 0, 0))",
            "two:find('lamp') ~= lamp and two:find('lamp/glass').parent == two:find('lamp')",
            "near(two:find('lamp').local_pos, v3(0, 0, -1)) and two:find('lamp'):get('light').power == 4",
            "two:get('say').n == 5 and car:get('say').n == 3",
            "two:get('say').to == two:find('lamp') and two:get('say').all[2] == two:find('glass')",
            "two:find('glass'):get('say') ~= glass:get('say')",
        ],
    );
    p.eval("three = lamp:copy({ parent = two })");
    yes(&mut p, &["three.parent == two and three.name == 'lamp'"]);
    assert!(p.error("car:copy({ poss = v3() })").contains("'poss' is no key it takes"));
}
#[test]
fn messages_reach_who_understands_them() {
    let mut p = play("obj_send");
    p.eval("car:add('say') glass:add('say')");
    assert_eq!(p.eval("return car:send('hurt', 2), car:send_down('hurt', 3), lamp:send('hurt', 1)"), "1 2 0");
    assert_eq!(p.said(), ["car 2", "car 5", "car/lamp/glass 3"]);
    p.eval("emit('won', { by = 'me' })");
    let mut heard = p.said();
    heard.sort();
    assert_eq!(heard, ["car heard me", "car/lamp/glass heard me"]);
    p.eval("lamp.active = false emit('won', { by = 'you' })");
    assert_eq!(p.said(), ["car heard you"]);
    p.eval("lamp.active = true glass:remove() emit('won', { by = 'us' })");
    assert_eq!(p.said(), ["car heard us"]);
    yes(&mut p, &["#world:components('say') == 1 and world:components('say')[1].object == car"]);
    yes(&mut p, &["#world:components('light') == 1 and world:components('light')[1].object == lamp"]);
    p.fine();
}
#[test]
fn a_camera_of_an_object_is_the_view() {
    let mut p = play("obj_camera");
    p.eval("eye = world:spawn({ parent = car, name = 'eye', pos = v3(0, 1, 0), camera = { fov = 33 } }) cam:use(eye)");
    p.steps(1);
    yes(&mut p, &["near(cam.pos, v3(10, 2, 0)) and cam.fov == 33"]);
    yes(&mut p, &["near(vector.normalize(cam.target - cam.pos), v3(-1, 0, 0))"]);
    p.eval("car.pos = v3(0, 0, 0)");
    p.steps(1);
    yes(&mut p, &["near(cam.pos, v3(0, 2, 0))"]);
    p.eval("cam:use(nil) cam.pos = v3(5, 5, 5)");
    p.steps(2);
    yes(&mut p, &["near(cam.pos, v3(5, 5, 5))"]);
}
#[test]
fn ten_thousand_removed_things_leave_no_handles() {
    let mut p = Play::new("handles", &[]);
    p.eval("stays = world:spawn({ name = 'stays' }) known = { [stays] = 'mine' }");
    p.steps(1);
    for _ in 0..10 {
        p.eval("for i = 1, 1000 do local e = world:spawn({ pos = v3(i, 0, 0) }) e:remove() end");
        p.steps(1);
    }
    let left = p.g.script.handles();
    assert!(left < 50, "{left} handles are left of 10,000");
    yes(&mut p, &["known[world:find('stays')] == 'mine' and world:find('stays') == stays"]);
    p.eval("stays = nil for k in known do known = { [k.name] = k } end");
    yes(&mut p, &["known.stays == world:find('stays') and known.stays.name == 'stays'"]);
}
#[test]
fn the_same_input_gives_the_same_run() {
    let scene = "[[entity]]\nname = \"a\"\ncomponents.walk = {}\n[[entity]]\nname = \"b\"\ncomponents.walk = {}\n";
    let walk = "local W = component({})\nfunction W:tick(dt) self.object.pos += v3(rand(-1, 1), 0, rand(-1, 1)) * dt end\n\
                return W\n";
    let p = Play::new("same", &[("scenes/s.toml", scene), ("scripts/components/walk.luau", walk)]);
    let go = || {
        let mut g = Game::new(&p.a, "s", Default::default()).unwrap();
        (0..60).for_each(|_| g.tick(&p.a, Input { dt: 1.0 / 60.0, ..Default::default() }, [1920, 1080]).unwrap());
        g.eval("return world:find('a').pos, world:find('b').pos").unwrap()
    };
    assert_eq!(go(), go());
}
