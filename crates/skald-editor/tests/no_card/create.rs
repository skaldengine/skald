use super::{
    Hand,
    objects::{pick, street},
};
use skald_edit::json;
use skald_editor::egui::PointerButton;

const SCENE: &str =
    "[[object]]\nname = \"cart\"\nmodel = \"crate\"\n\n[[object]]\nname = \"post\"\nmodel = \"crate\"\n";
const FILE: &str = "scenes/street.toml";

fn run(h: &mut Hand, command: &str) -> String {
    h.shell.ed.run(command);
    h.frames(3);
    let text = h.shell.ed.docs.p.text(FILE).unwrap();
    for old in ["entity", "light", "prefab", "vehicle"] {
        assert!(!text.contains(&format!("[[{old}]]")), "{command} wrote the old form:\n{text}");
    }
    text
}

#[test]
fn the_menu_create_makes_objects_in_a_scene_of_objects() {
    let (_place, mut h) = street("create", &[(FILE, SCENE)]);
    for (command, name) in [
        ("make.thing", "wall"),
        ("make.point", "light"),
        ("make.spot", "light_2"),
        ("make.area", "light_3"),
        ("make.fire", "fire"),
    ] {
        let text = run(&mut h, command);
        assert!(text.contains(&format!("name = \"{name}\"")), "{command}:\n{text}");
        let p = &h.shell.ed.docs.p;
        let (all, i) = p.object_at(h.shell.ed.select.primary().unwrap()).expect(command);
        assert_eq!(all.name(i), name);
    }
    for command in ["make.mist", "make.wind", "make.trigger", "make.indoor", "make.pool", "make.river"] {
        run(&mut h, command);
    }
    (0..11).for_each(|_| h.key("Ctrl+Z"));
    assert_eq!(h.shell.ed.docs.p.text(FILE).unwrap(), SCENE);
}

#[test]
fn wheels_joints_and_effects_find_the_chosen_objects() {
    let (_place, mut h) = street("wheels", &[(FILE, SCENE)]);
    let post = pick(&mut h, "post");
    let cart = pick(&mut h, "cart");
    h.shell.ed.select.set([post, cart]);
    let text = run(&mut h, "make.joint");
    assert!(text.contains("[[joint]]") && text.contains("\"cart\"") && text.contains("\"post\""), "{text}");
    pick(&mut h, "cart");
    let text = run(&mut h, "make.vehicle");
    let p = &h.shell.ed.docs.p;
    let all = p.objects(FILE).unwrap();
    let values = p.object_values(&all, all.at("cart").unwrap());
    assert!(["body", "collider", "vehicle"].iter().all(|c| values.has(c)), "{text}");
    for (wheel, steer) in [("fl", true), ("fr", true), ("bl", false), ("br", false)] {
        let at = all.at(&format!("cart/wheel_{wheel}")).unwrap_or_else(|| panic!("no wheel {wheel}:\n{text}"));
        let steers = p.object_values(&all, at).get("wheel.steer").is_some_and(|v| v == json!(true));
        assert_eq!(steers, steer, "{wheel}");
    }
}

#[test]
fn every_simple_shape_comes_from_the_menu_and_goes_with_undo() {
    let (_place, mut h) = street("shapes", &[(FILE, SCENE)]);
    let shapes = [
        ("cube", "block_box", "box"),
        ("sphere", "block_sphere", "sphere"),
        ("cylinder", "block_cylinder", "cylinder"),
        ("capsule", "block_capsule", "capsule"),
        ("plane", "block_plane", "box"),
        ("ramp", "block_ramp", "hull"),
    ];
    for (name, model, collider) in shapes {
        run(&mut h, &format!("make.{name}"));
        let p = &h.shell.ed.docs.p;
        let (all, i) = p.object_at(h.shell.ed.select.primary().unwrap()).expect(name);
        let values = p.object_values(&all, i);
        assert_eq!(all.name(i), name);
        assert_eq!(values.get("model.name"), Some(json!(model)));
        assert_eq!(values.get("collider.shape"), Some(json!(collider)));
        assert!(p.game().join(format!("models/{model}.skraw")).exists(), "{model}");
    }
    assert!(h.shell.ed.docs.p.text("materials.toml").unwrap().contains("[block]"));
    let text = run(&mut h, "make.cube");
    assert!(text.contains("name = \"cube_2\""), "{text}");
    (0..7).for_each(|_| h.key("Ctrl+Z"));
    assert_eq!(h.shell.ed.docs.p.text(FILE).unwrap(), SCENE);
}

#[test]
fn a_right_click_on_an_object_puts_a_shape_below_it() {
    let (_place, mut h) = street("shape_below", &[(FILE, SCENE)]);
    h.click_at(h.at("cart"), PointerButton::Secondary);
    h.click("3D object");
    h.click("Sphere");
    let text = h.shell.ed.docs.p.text(FILE).unwrap();
    assert!(text.contains("name = \"cart/sphere\"") && text.contains("model = \"block_sphere\""), "{text}");
    h.key("Ctrl+Z");
    assert_eq!(h.shell.ed.docs.p.text(FILE).unwrap(), SCENE);
}
