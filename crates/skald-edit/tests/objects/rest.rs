use crate::{act, fails, game, paths, seen, street, trip, value};
use serde_json::{Value, json};

const HALL: &str = concat!(
    "[[object]]\nname = \"hall\"\npos = [10, 0, 0]\nrot = [90, 0, 0]\n\n",
    "[[object]]\nname = \"bus\"\npos = [1, 0, 0]\ndriver = { lamps = [\"bus/lamp\", \"hall\"] }\n\n",
    "[[object]]\nname = \"bus/lamp\"\nlight = true\n\n[[object]]\nmodel = \"crate\"\n\n[[object]]\nname = \"end\"\n",
);

#[test]
fn copies_have_their_own_names_and_know_their_own_parts() {
    let (place, mut p) = game("copy", &[("scenes/s.toml", HALL)]);
    let args = json!({"what": "bus", "count": 2, "step": [3, 0, 0], "scene": "s"});
    assert_eq!(trip(&place, &mut p, "object.copy", args).more["paths"], json!(["bus_2", "bus_3"]));
    assert_eq!(
        paths(&mut p, json!({})),
        ["hall", "bus", "bus/lamp", "bus_2", "bus_2/lamp", "bus_3", "bus_3/lamp", "crate#1", "end"]
    );
    assert_eq!(value(&mut p, "bus_3", "pos"), json!([7, 0, 0]));
    assert_eq!(value(&mut p, "bus_2", "driver.lamps"), json!(["bus_2/lamp", "hall"]));
    trip(&place, &mut p, "object.copy", json!({"what": "crate#1", "step": [0, 0, 1]}));
    assert_eq!(paths(&mut p, json!({"what": "model:crate"})), ["crate#1", "crate#2"]);
    let below = trip(&place, &mut p, "object.copy", json!({"what": ["bus", "crate#1"], "to": "hall"}));
    assert_eq!(below.more["paths"], json!(["hall/bus", "hall/crate"]));
    let world = act(&mut p, "object.get", json!({"what": "hall/bus"})).more["objects"][0]["world"]["pos"].clone();
    assert_eq!(world, json!([1.0, 0.0, 0.0]));
    let many = fails(&mut p, "object.copy", json!({"what": "bus", "count": 0}));
    assert!(many.contains("between 1 and 1000"), "{many}");
}

#[test]
fn a_copy_leaves_the_heading_of_its_section_behind() {
    let text = "# ------ Cars\n\n# the red one\n[[object]]\nname = \"bus\"\n";
    let (place, mut p) = game("heading", &[("scenes/s.toml", text)]);
    trip(&place, &mut p, "object.copy", json!({"what": "bus", "scene": "s"}));
    assert_eq!(paths(&mut p, json!({"scene": "s"})), ["bus", "bus_2"]);
    let now = p.text("scenes/s.toml").unwrap();
    assert_eq!([now.matches("Cars").count(), now.matches("# the red one").count()], [1, 2], "{now}");
}

#[test]
fn copies_count_on_and_leave_one_empty_line_between_them() {
    let one = |name: &str| format!("[[object]]\nname = \"{name}\"\n");
    let (place, mut p) = game("counted", &[("scenes/s.toml", &one("coin1"))]);
    p.open_scene("s").unwrap();
    trip(&place, &mut p, "object.add", json!({"name": "door"}));
    let made = trip(&place, &mut p, "object.copy", json!({"what": "coin1", "count": 2, "step": [2, 0, 0]}));
    assert_eq!(made.more["paths"], json!(["coin2", "coin3"]));
    trip(&place, &mut p, "object.set", json!({"what": ["coin2", "coin3"], "key": "scale", "value": 2}));
    assert_eq!((value(&mut p, "coin2", "scale"), value(&mut p, "coin3", "scale")), (json!(2), json!(2)));
    let now = p.text("scenes/s.toml").unwrap();
    assert!(!now.contains("\n\n\n") && now.matches("\n\n[[object]]").count() == 3, "{now}");
}

#[test]
fn a_group_leaves_everything_where_it_is() {
    let (place, mut p) = game("group", &[("scenes/s.toml", HALL)]);
    p.open_scene("s").unwrap();
    let made = trip(&place, &mut p, "object.group", json!({"what": ["bus", "crate#1"], "name": "yard"}));
    assert_eq!(made.more["path"], json!("yard"));
    assert_eq!(paths(&mut p, json!({})), ["hall", "yard", "yard/bus", "yard/bus/lamp", "yard/crate", "end"]);
    assert_eq!(value(&mut p, "yard/bus", "driver.lamps"), json!(["bus/lamp", "hall"]));
    trip(&place, &mut p, "object.group", json!({"what": ["yard/bus/lamp", "yard/crate"], "name": "things"}));
    assert_eq!(paths(&mut p, json!({"what": "yard/things/*"})), ["yard/things/lamp", "yard/things/crate"]);
    assert_eq!(value(&mut p, "yard/things/lamp", "pos"), json!([1, 0, 0]));
}

#[test]
fn who_still_names_what_is_gone_is_told() {
    let script = "local l = world:find(\"bus/lamp\")\nlocal h = world:find(\"hall\")\n";
    let (place, mut p) = game("delete", &[("scenes/s.toml", HALL), ("scripts/s.luau", script)]);
    p.open_scene("s").unwrap();
    let gone = trip(&place, &mut p, "object.delete", json!({"what": "bus/lamp"}));
    assert_eq!(gone.more["references"], json!([{"object": "bus", "key": "driver.lamps.0", "value": "bus/lamp"}]));
    assert_eq!(gone.more["scripts"][0]["line"], json!(1));
    let gone = trip(&place, &mut p, "object.delete", json!({"what": ["bus", "crate#1"]}));
    assert_eq!(gone.more.get("references"), None);
    assert_eq!(paths(&mut p, json!({})), ["hall", "end"]);
}

#[test]
fn a_part_of_a_copy_is_left_out() {
    let (place, mut p) = street("part");
    p.open_scene("street").unwrap();
    act(&mut p, "object.add", json!({"parent": "taxi/lamp_l", "name": "moth"}));
    trip(&place, &mut p, "object.delete", json!({"what": "taxi/lamp_l"}));
    let text = place.read("scenes/street.toml");
    assert!(text.contains("without = [\"lamp_l\"]") && !text.contains("set.") && !text.contains("moth"), "{text}");
    trip(&place, &mut p, "object.delete", json!({"what": ["taxi/lamp_r", "taxi/wheel_fl"]}));
    assert!(place.read("scenes/street.toml").contains("without = [\"lamp_l\", \"lamp_r\", \"wheel_fl\"]"));
    trip(&place, &mut p, "prefab.revert", json!({"what": "taxi"}));
    assert_eq!(paths(&mut p, json!({"what": "taxi/*"})).len(), 7);
}

#[test]
fn components_come_and_go() {
    let (place, mut p) = street("components");
    p.open_scene("street").unwrap();
    let mut step = |name: &str, args: Value| {
        trip(&place, &mut p, name, args);
        place.read("scenes/street.toml")
    };
    let text =
        step("component.add", json!({"what": "taxi/flag", "name": "light", "with": {"power": 3, "light.range": 7}}));
    assert!(text.contains("light = { power = 3, range = 7 }"), "{text}");
    let text = step("component.add", json!({"what": "crate#1", "name": "body", "with": {"mass": 5}}));
    assert!(text.contains("body = 5\n"), "{text}");
    let text = step("component.add", json!({"what": "crate#2", "name": "driver"}));
    assert!(text.ends_with("driver = true\n"), "{text}");
    let text = step("component.remove", json!({"what": "crate#2", "name": "driver"}));
    assert!(!text.contains("driver"), "{text}");
    let text = step("component.remove", json!({"what": "taxi/lamp_l", "name": "light"}));
    assert!(text.contains("set.\"lamp_l\".light = false"), "{text}");
    let text = step("component.add", json!({"what": "taxi/lamp_l", "name": "light"}));
    assert!(!text.contains("lamp_l"), "{text}");
    let text = step("component.remove", json!({"what": "taxi", "name": "driver"}));
    assert!(text.contains("driver = false"), "{text}");
    let text = step("object.unset", json!({"what": "taxi", "key": "driver"}));
    assert!(!text.contains("driver"), "{text}");
    let none = fails(&mut p, "component.remove", json!({"what": "taxi/flag", "name": "wheel"}));
    assert!(none.contains("taxi/flag has no wheel"), "{none}");
    let twice = fails(&mut p, "component.add", json!({"what": "taxi", "name": "driver"}));
    assert!(twice.contains("already has driver"), "{twice}");
    let bare = fails(&mut p, "component.add", json!({"what": "taxi/flag", "name": "collider"}));
    assert!(bare.contains("shape"), "{bare}");
    let same = act(&mut p, "object.unset", json!({"what": "taxi", "key": "glow"}));
    assert!(same.changed.is_empty() && same.warnings[0].contains("nothing to take away"), "{:?}", same.warnings);
}

#[test]
fn a_new_component_is_known_until_it_is_taken_back() {
    let driver = crate::DRIVER.replace("\r\n", "\n");
    let files = [("scenes/s.toml", "[[object]]\nname = \"bus\"\n"), ("scripts/components/driver.luau", &driver)];
    let (place, mut p) = game("new", &files);
    p.open_scene("s").unwrap();
    let made = trip(&place, &mut p, "component.new", json!({"name": "race_bus", "like": "driver"}));
    assert_eq!(made.more["file"], json!("scripts/components/race_bus.luau"));
    let text = place.read("scripts/components/race_bus.luau");
    assert_eq!(text, driver.replace("Driver", "RaceBus"));
    trip(&place, &mut p, "component.add", json!({"what": "bus", "name": "race_bus", "with": {"speed": 9}}));
    act(&mut p, "edit.undo", json!({"count": 2}));
    let gone = fails(&mut p, "component.add", json!({"what": "bus", "name": "race_bus"}));
    assert!(gone.contains("there is no component 'race_bus'"), "{gone}");
    trip(&place, &mut p, "component.new", json!({"name": "gate"}));
    act(&mut p, "component.add", json!({"what": "bus", "name": "gate"}));
    for (name, says) in [("driver", "already a component"), ("Gate 2", "use a-z"), ("light", "already a component")] {
        let error = fails(&mut p, "component.new", json!({"name": name}));
        assert!(error.contains(says), "{name}: {error}");
    }
    let engine = fails(&mut p, "component.new", json!({"name": "lamp", "like": "light"}));
    assert!(engine.contains("part of the engine"), "{engine}");
}

#[test]
fn only_what_really_moved_is_kept() {
    let (place, mut p) = street("keep");
    p.open_scene("street").unwrap();
    let still = json!({"pos": [4.0005, 0.0, -12.0], "rot": [360.0, 0.0, 0.0], "scale": [1.0, 1.0, 1.0]});
    assert!(act(&mut p, "object.keep", json!({"what": "taxi", "with": still})).changed.is_empty());
    let moved = json!({"pos": [4.0, 0.0, -8.0], "rot": [30.0, 0.0, 0.0], "scale": [2.0, 2.0, 2.0]});
    trip(&place, &mut p, "object.keep", json!({"what": "taxi", "with": moved}));
    let text = place.read("scenes/street.toml");
    assert!(text.contains("pos = [4, 0, -8]") && text.contains("scale = 2\n"), "{text}");
    let none = fails(&mut p, "object.keep", json!({"what": "taxi"}));
    assert!(none.contains("no running values"), "{none}");
}

#[test]
fn files_are_put_in_order_and_split_without_a_change_to_the_scene() {
    let scene = concat!(
        "# a camp\n# in the wood\n\n[[object]]\nname = \"camp/fire\"\nlight = true\nglow = 0 # as the prefab\n\n",
        "[[object]]\nname = \"tree\"\n\n[[object]]\nname = \"camp\"\n\n[[object]]\nname = \"camp/tent\"\nmodel = \"tent\"\n\n",
        "[[object]]\nname = \"tree/leaf\"\n\n[[object]]\nname = \"camp/fire/pot\"\nmodel = \"pot\"\n",
    );
    let (place, mut p) = game("files", &[("scenes/s.toml", scene)]);
    let list = act(&mut p, "scene.list", json!({"name": "s"})).more["files"].clone();
    assert_eq!(list, json!([{"file": "scenes/s.toml", "lines": 24, "objects": 6}]));
    let before = seen(&place, &p, "s");
    trip(&place, &mut p, "scene.format", json!({}));
    let text = place.read("scenes/s.toml");
    let names: Vec<&str> = text.lines().filter_map(|l| l.strip_prefix("name = ")).collect();
    let want = ["tree", "tree/leaf", "camp", "camp/fire", "camp/fire/pot", "camp/tent"].map(|n| format!("\"{n}\""));
    assert_eq!(names, want);
    assert!(text.contains("glow = 0 # as the prefab"), "{text}");
    let sorted = |mut all: Vec<(String, String)>| {
        all.sort();
        all
    };
    let before = sorted(before);
    assert_eq!(sorted(seen(&place, &p, "s")), before);
    assert!(act(&mut p, "scene.format", json!({})).changed.is_empty());
    let files = trip(&place, &mut p, "scene.split", json!({"lines": 8})).more["files"].clone();
    assert!(files.as_array().unwrap().len() > 1, "{files}");
    let holds = |f: &Value, name: &str| place.read(f["file"].as_str().unwrap()).contains(name);
    for file in files.as_array().unwrap() {
        assert_eq!(holds(file, "\"camp\""), holds(file, "camp/fire/pot"), "{files}");
        assert_eq!(holds(file, "\"tree\""), holds(file, "tree/leaf"), "{files}");
    }
    assert_eq!(sorted(seen(&place, &p, "s")), before);
}
