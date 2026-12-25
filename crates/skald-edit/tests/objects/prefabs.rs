use crate::{act, fails, game, hilfe::Place, paths, seen, street, trip, value};
use serde_json::{Value, json};
use skald_edit::Project;

fn same(place: &Place, p: &mut Project, scene: &str, name: &str, args: Value, renamed: &[(&str, &str)]) {
    p.save().unwrap();
    let before = seen(place, p, scene);
    trip(place, p, name, args.clone());
    p.save().unwrap();
    let mut after = seen(place, p, scene);
    for (path, _) in &mut after {
        for (new, old) in renamed {
            *path = path.replacen(new, old, 1);
        }
    }
    let sorted = |mut all: Vec<(String, String)>| {
        all.sort();
        all
    };
    let (before, after) = (sorted(before), sorted(after));
    for (old, new) in before.iter().zip(&after) {
        assert_eq!(old, new, "{name} {args}");
    }
    assert_eq!(before.len(), after.len(), "{name} {args}");
}

#[test]
fn a_prefab_made_from_an_object_changes_nothing_in_the_scene() {
    let (place, mut p) = street("make");
    p.open_scene("street").unwrap();
    same(&place, &mut p, "street", "prefab.make", json!({"what": "taxi", "name": "cab"}), &[]);
    let text = "[root]\nprefab = \"car\"\nset.\"lamp_l\".light.power = 90\n\n[[object]]\nname = \"flag\"\nmodel = \"flag\"\npos = [0, 1.4, 0]\n";
    assert_eq!(place.read("prefabs/cab.toml"), text);
    let front = "[[object]]\nname = \"taxi\"\nprefab = \"cab\"\npos = [4, 0, -12]\n\n[[object]]\nname = \"patrol\"";
    assert!(place.read("scenes/street.toml").starts_with(front), "{}", place.read("scenes/street.toml"));
    p.open_scene("village").unwrap();
    same(
        &place,
        &mut p,
        "village",
        "prefab.make",
        json!({"what": "village", "name": "place", "scene": "village"}),
        &[],
    );
    assert_eq!(paths(&mut p, json!({"scene": "village"})), ["village"]);
    assert!(place.read("prefabs/place.toml").contains("name = \"baker/light/arm/moth\""));
    let taken = fails(&mut p, "prefab.make", json!({"what": "patrol", "name": "cab", "scene": "street"}));
    assert!(taken.contains("prefabs/cab.toml already exists"), "{taken}");
}

#[test]
fn an_unpacked_prefab_leaves_the_same_objects() {
    let (place, mut p) = street("unpack");
    p.open_scene("street").unwrap();
    same(&place, &mut p, "street", "prefab.unpack", json!({"what": "taxi"}), &[]);
    let text = place.read("scenes/street.toml");
    assert!(text.contains("name = \"taxi/lamp_l\"\npos = [-0.62, 0.66, -2.05]\nlight = { kind = \"spot\""), "{text}");
    assert!(text.contains("power = 90, range = 70"), "{text}");
    same(&place, &mut p, "street", "prefab.unpack", json!({"what": "patrol"}), &[]);
    let text = place.read("scenes/street.toml");
    assert!(text.contains("prefab = \"car\"") && text.contains("without = [\"driver_cam\"]"), "{text}");
    same(&place, &mut p, "street", "prefab.unpack", json!({"what": "patrol"}), &[]);
    assert!(!place.read("scenes/street.toml").contains("prefab"));
    p.open_scene("village").unwrap();
    let all = json!({"what": "village/baker", "all": true, "scene": "village"});
    same(&place, &mut p, "village", "prefab.unpack", all, &[("baker/walls/", "baker/walls#1/")]);
    let smith = json!({"what": "village/smith", "all": true, "scene": "village"});
    trip(&place, &mut p, "prefab.unpack", smith);
    assert!(!place.read("scenes/village.toml").contains("smith/light/arm"));
}

#[test]
fn what_differs_is_listed_applied_and_taken_back() {
    let (place, mut p) = street("differs");
    p.open_scene("street").unwrap();
    act(&mut p, "object.set", json!({"what": "taxi", "with": {"driver.speed": 30, "tags": ["cab"]}}));
    act(&mut p, "object.delete", json!({"what": "taxi/driver_cam"}));
    let list = |p: &mut Project, what: &str| act(p, "prefab.changes", json!({"what": what})).more["changes"].clone();
    let want = json!([
        {"path": "taxi", "key": "driver.speed", "own": 30, "prefab": 22},
        {"path": "taxi", "key": "tags", "own": ["cab"], "prefab": []},
        {"path": "taxi/lamp_l", "key": "light.power", "own": 90, "prefab": 160},
        {"path": "taxi/driver_cam", "left_out": true},
        {"path": "taxi/flag", "added": true},
    ]);
    assert_eq!(list(&mut p, "taxi"), want);
    assert_eq!(list(&mut p, "taxi/lamp_l"), json!([want[2]]));

    let one = trip(&place, &mut p, "prefab.apply", json!({"what": "taxi", "key": "driver.speed"}));
    assert_eq!(one.more["instances"], json!(2));
    assert_eq!(
        (value(&mut p, "taxi", "driver.speed"), value(&mut p, "patrol", "driver.speed")),
        (json!(30), json!(40))
    );
    assert!(!place.read("scenes/street.toml").contains("driver"), "{}", place.read("scenes/street.toml"));
    trip(&place, &mut p, "prefab.revert", json!({"what": "taxi/lamp_l"}));
    assert_eq!(value(&mut p, "taxi/lamp_l", "light.power"), json!(160));

    let all = trip(&place, &mut p, "prefab.apply", json!({"what": "taxi"}));
    assert_eq!(all.more["instances"], json!(2));
    assert_eq!(list(&mut p, "taxi"), json!([]));
    let car = place.read("prefabs/car.toml");
    assert!(
        car.contains("name = \"flag\"") && !car.contains("driver_cam") && car.contains("tags = [\"cab\"]"),
        "{car}"
    );
    assert_eq!(value(&mut p, "patrol/flag", "pos"), json!([0, 1.4, 0]));
    assert!(!place.read("prefabs/police.toml").contains("without"), "{}", place.read("prefabs/police.toml"));
    let none = fails(&mut p, "prefab.apply", json!({"what": "taxi"}));
    assert!(none.contains("is the same as its prefab"), "{none}");
}

#[test]
fn a_change_can_go_farther_up() {
    let (place, mut p) = street("farther");
    p.open_scene("street").unwrap();
    act(&mut p, "object.set", json!({"what": "patrol/lamp_r", "key": "light.power", "value": 50}));
    act(&mut p, "object.set", json!({"what": "patrol", "key": "driver.speed", "value": 60}));
    let up = json!({"what": "patrol/lamp_r", "to": "car"});
    trip(&place, &mut p, "prefab.apply", up);
    assert_eq!(value(&mut p, "taxi/lamp_r", "light.power"), json!(50));
    trip(&place, &mut p, "prefab.apply", json!({"what": "patrol", "key": "driver.speed", "to": "car"}));
    assert_eq!(
        (value(&mut p, "taxi", "driver.speed"), value(&mut p, "patrol", "driver.speed")),
        (json!(60), json!(60))
    );
    assert!(place.read("scenes/street.toml").contains("speed = 60"), "police still says 40, so the copy keeps its own");
    let wrong = fails(&mut p, "prefab.apply", json!({"what": "patrol", "key": "driver.speed", "to": "house"}));
    assert!(wrong.contains("does not come from 'house', only from police, car"), "{wrong}");
}

#[test]
fn a_variant_starts_without_differences() {
    let (place, mut p) = street("variant");
    p.open_scene("street").unwrap();
    let made = trip(&place, &mut p, "prefab.variant", json!({"prefab": "car", "name": "van"}));
    assert_eq!(made.more["file"], json!("prefabs/van.toml"));
    assert_eq!(place.read("prefabs/van.toml"), "[root]\nprefab = \"car\"\n");
    act(&mut p, "object.add", json!({"name": "van", "prefab": "van"}));
    trip(&place, &mut p, "object.set", json!({"scene": "prefabs/van", "what": "/", "key": "driver.speed", "value": 9}));
    assert_eq!(value(&mut p, "scenes/street.toml:27", "driver.speed"), json!(9));
}

#[test]
fn a_part_that_goes_is_forgotten_everywhere() {
    let house =
        "[[object]]\nname = \"arm\"\n\n[[object]]\nname = \"arm/lamp\"\nlight = true\n\n[[object]]\nname = \"oven\"\n";
    let scene = concat!(
        "[[object]]\nname = \"one\"\nprefab = \"house\"\nset.\"arm/lamp\".light.power = 2\nset.\"oven\".glow = 1\n\n",
        "[[object]]\nname = \"two\"\nprefab = \"house\"\nwithout = [\"arm/lamp\", \"oven\"]\n\n",
        "[[object]]\nname = \"bus\"\ndriver = { lamps = [\"one/arm/lamp\"] }\n",
    );
    let (place, mut p) = game("forget", &[("prefabs/house.toml", house), ("scenes/s.toml", scene)]);
    let answer = trip(&place, &mut p, "object.delete", json!({"what": "arm", "scene": "prefabs/house"}));
    let want = json!([{"object": "bus", "key": "driver.lamps.0", "value": "one/arm/lamp"}]);
    assert_eq!(answer.more["references"], want);
    let text = place.read("scenes/s.toml");
    assert!(!text.contains("set.\"arm") && text.contains("set.\"oven\".glow = 1"), "{text}");
    assert!(text.contains("without = [\"oven\"]"), "{text}");
}
