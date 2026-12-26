use super::{Play, support::game};
use skald_asset::MeshInfo;
use std::sync::Arc;

const DRIVER: &str = include_str!("../../../skald-scene/tests/objects/game/scripts/components/driver.luau");
const SCENE: &str = "[[entity]]\nname = \"road\"\npos = [0, -0.5, 0]\n\
                     collider = { shape = \"box\", size = [400, 0.5, 400] }\n";
const CAR: &str = r#"
car = world:spawn({
    name = "taxi", pos = v3(0, 0.1, 0), collider = { shape = "box", size = { 0.9, 0.6, 2.1 }, offset = { 0, 0.7, 0 } },
    body = { mass = 1200 },
})
for name, at in { wheel_fl = v3(-0.8, 0.35, -1.3), wheel_fr = v3(0.8, 0.35, -1.3), wheel_bl = v3(-0.8, 0.35, 1.3),
    wheel_br = v3(0.8, 0.35, 1.3) } do
    world:spawn({ parent = car, name = name, pos = at, wheel = { radius = 0.35, steer = at.z < 0 } })
end
for name, x in { lamp_l = -0.62, lamp_r = 0.62 } do
    world:spawn({ parent = car, name = name, pos = v3(x, 0.66, -2.05),
        light = { kind = "spot", dir = { 0, -0.075, -1 }, power = 160, range = 70 } })
end
world:spawn({ parent = car, name = "driver_cam", pos = v3(-0.36, 1.21, 0.3), camera = { fov = 58 } })
car:add("vehicle", { power = 2200, brake = 1500 })
car:add("driver", { speed = 12 })
"#;
const TAXI: &str = "[[object]]\nname = \"road\"\npos = [0, -0.5, 0]\n\
                    collider = { shape = \"box\", size = [400, 0.5, 400] }\n\
                    [[object]]\nname = \"taxi\"\nprefab = \"car\"\npos = [0, 0.1, 0]\ndriver.speed = 12\n";
const PREFAB: &str = include_str!("../../../skald-scene/tests/objects/game/prefabs/car.toml");
const BOT: &str = "-- scene: s\nlocal t = 0\nreturn function(dt)\n    t += dt\n    \
if t < 1 then return {} end\n    if t < 6 then return { y = 1 } end\n    \
if t < 6.1 then return { use = true } end\n    return { y = 1, x = 0.5 }\nend\n";

fn drive(name: &str, scene: &str, script: &str) {
    let files = [
        ("scenes/s.toml", scene),
        ("scripts/s.luau", script),
        ("bots/drive.luau", BOT),
        ("prefabs/car.toml", PREFAB),
        ("scripts/components/driver.luau", DRIVER),
    ];
    let mut a = game(&format!("components_{name}"), &files);
    for model in ["car_body", "wheel"] {
        a.models.insert(model.into(), Arc::new(MeshInfo::default()));
    }
    let mut p = Play::begin(name, a);
    p.g.set_bot(&p.a, Some("drive")).unwrap();
    p.fine();
    p.steps(355);
    let num = |p: &mut Play, code: &str| p.eval(&format!("return {code}")).parse::<f32>().unwrap();
    let (z, speed) = (num(&mut p, "car.pos.z"), num(&mut p, "car:get('vehicle').speed"));
    assert!(z < -17.0, "the car is at {z}");
    assert!((6.0..13.5).contains(&speed), "{speed} m/s with a top speed of 12");
    assert_eq!(
        p.eval("return car:find('lamp_l').active, dist(cam.pos, car:find('driver_cam').pos) < 0.01"),
        "true true"
    );
    p.steps(120);
    assert_eq!(p.eval("return car:find('lamp_l').active, car:find('lamp_r').active"), "false false");
    let yaw = num(&mut p, "math.abs((car.yaw + 180) % 360 - 180)");
    assert!(yaw > 5.0, "steering turned it by {yaw} degrees");
    let up = num(&mut p, "car.up.y");
    assert!(up > 0.95, "it leans: its upward direction has a height of {up}");
    p.fine();
}
#[test]
fn a_bot_drives_the_car_a_script_puts_together() {
    drive("drive", SCENE, CAR);
}
#[test]
fn a_bot_drives_the_car_of_page_one_in_its_scene() {
    drive("drive_scene", TAXI, "car = world:find(\"taxi\")\n");
}
#[test]
fn a_bot_drives_the_car_of_page_one_from_a_script() {
    let script = "car = world:spawn({ prefab = 'car', name = 'taxi', pos = v3(0, 0.1, 0), driver = { speed = 12 } })\n";
    drive("drive_prefab", &format!("preload = [\"car\"]\n{SCENE}"), script);
}
