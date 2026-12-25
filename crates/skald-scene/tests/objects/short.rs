use crate::text_as_scene;
use glam::{Quat, Vec3};
use serde_json::json;
use skald_scene::object::{DEPTH, Path, Place};

fn path(text: &str) -> Path {
    Path::new(text).unwrap()
}

#[test]
fn a_component_can_be_written_short_and_taken_away() {
    let lantern = |more: &str| {
        let scene = format!("[[object]]\nname = \"post\"\nprefab = \"lantern\"\n{more}\n");
        text_as_scene(&scene, None).unwrap()
    };
    assert_eq!(lantern("model = \"pole\"")[0].components["model"]["name"].value, json!("pole"));
    assert_eq!(lantern("body = 12")[0].components["body"]["mass"].value, json!(12));
    assert!(lantern("driver = true")[0].components["driver"].is_empty());
    assert!(lantern("set.\"arm/lamp\".light = false")[2].components.is_empty());
    assert!(!lantern("model = false")[0].components.contains_key("model"));
    let off = &lantern("set.\"arm/lamp\".light.active = false")[2].components["light"];
    assert_eq!((&off["active"].value, &off["power"].value), (&json!(false), &json!(20)));
}

#[test]
fn a_path_knows_its_family() {
    let wheel = path("street/car/wheel");
    assert_eq!((wheel.name(), wheel.depth(), wheel.parent()), ("wheel", 3, Some(path("street/car"))));
    assert!(wheel.is_below(&path("street")) && !path("cart/wheel").is_below(&path("car")));
    assert!(wheel.ends_with("car/wheel") && !wheel.ends_with("ar/wheel") && !wheel.ends_with("car"));
    assert_eq!(wheel.moved(&path("street/car"), &path("taxi")), Some(path("taxi/wheel")));
    assert_eq!(path("cart").moved(&path("car"), &path("taxi")), None);
    assert_eq!(path("car").join("lamp"), Ok(path("car/lamp")));
    assert_eq!(serde_json::from_value::<Path>(json!("a/b")).unwrap(), path("a/b"));
    assert_eq!(serde_json::to_value(&wheel).unwrap(), json!("street/car/wheel"));
    for wrong in ["", "/car", "car/", "car//wheel", &["x"; DEPTH + 1].join("/")] {
        assert!(Path::new(wrong).is_err(), "{wrong}");
    }
}

#[test]
fn a_reference_is_looked_up_from_the_nearest() {
    let words = ["village/gate/bell", "village/bell", "bell"].map(String::from);
    assert_eq!(path("village/gate").search("bell"), words);
    assert_eq!(path("village/gate").search("/bell"), ["bell"]);
}

#[test]
fn a_place_goes_down_and_back_up() {
    let turn = |y: f32| Quat::from_rotation_y(y.to_radians());
    let car = Place { pos: Vec3::new(4.0, 0.0, -12.0), rot: turn(90.0), scale: Vec3::splat(2.0) };
    let lamp = Place { pos: Vec3::new(1.0, 0.5, 0.0), rot: turn(30.0), scale: Vec3::new(1.0, 3.0, 1.0) };
    let world = car.below(lamp);
    assert!(
        world.is_near(
            Place { pos: Vec3::new(4.0, 1.0, -14.0), rot: turn(120.0), scale: Vec3::new(2.0, 6.0, 2.0) },
            1e-5
        )
    );
    assert!(world.seen_from(car).is_near(lamp, 1e-5));
    let flat = Place { scale: Vec3::new(1.0, 0.0, 1.0), ..Place::at(Vec3::X) };
    assert!(world.seen_from(flat).pos.is_finite());
}
