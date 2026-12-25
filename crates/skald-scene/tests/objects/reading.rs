use crate::{file, known, one, scene, table, text_as_scene};
use serde_json::json;
use skald_scene::object::{Object, Place, read};

fn listed(all: &[Object]) -> Vec<String> {
    let places = Object::places(all);
    let line = |(o, p): (&Object, &Place)| {
        let words: Vec<&str> = o.components.keys().map(String::as_str).collect();
        let pos = p.pos.to_array().map(|x| ((x * 100.0).round() / 100.0 + 0.0).to_string()).join(" ");
        let row =
            format!("{} | {} | {pos} | {} | {}", o.path, o.prefab.as_deref().unwrap_or(""), words.join(" "), o.at);
        row.split_whitespace().collect::<Vec<_>>().join(" ")
    };
    all.iter().zip(&places).map(line).collect()
}
fn expect(name: &str) {
    let want = file(&format!("game/{name}.txt")).unwrap();
    let have = listed(&scene(name));
    assert_eq!(have, want.lines().collect::<Vec<_>>(), "\n{}", have.join("\n"));
}

#[test]
fn a_street_with_a_car_and_its_variant() {
    expect("street");
    let all = scene("street");
    let light = |path: &str| one(&all, path).components["light"].clone();
    let (own, plain) = (light("taxi/lamp_l"), light("taxi/lamp_r"));
    assert_eq!((&own["power"].value, &plain["power"].value), (&json!(90), &json!(160)));
    assert_eq!(own["power"].at.to_string(), "scenes/street.toml:10");
    assert_eq!(own["range"].at.to_string(), "prefabs/car.toml:37");
    assert_eq!(light("patrol/lamp_l")["color"].value, json!([0.8, 0.9, 1]));
    let speed = |path: &str| one(&all, path).components["driver"]["speed"].value.clone();
    assert_eq!((speed("taxi"), speed("patrol")), (json!(22), json!(40)));
    assert_eq!(one(&all, "patrol/siren").by.to_string(), "scenes/street.toml:12");
    assert!(!one(&all, "crate#1").named && one(&all, "taxi/lamp_l").named);
}

#[test]
fn a_village_of_prefabs_inside_prefabs() {
    expect("village");
    let all = scene("village");
    let lamp = &one(&all, "village/baker/light/arm/lamp").components["light"];
    assert_eq!((&lamp["power"].value, &lamp["range"].value), (&json!(12), &json!(9)));
    let glow = |path: &str| one(&all, path).looks["glow"].value.clone();
    assert_eq!((glow("village/baker/oven"), glow("village/smith/oven")), (json!(8), json!(3)));
    assert!(!one(&all, "village/smith").active && one(&all, "village/smith/oven").active);
}

#[test]
fn parents_stand_before_their_children() {
    for all in ["street", "village"].map(scene) {
        for (i, o) in all.iter().enumerate() {
            assert!(o.parent.is_none_or(|p| p < i && Some(all[p].path.clone()) == o.path.parent()), "{}", o.path);
        }
    }
}

#[test]
fn a_scene_may_be_spread_over_files() {
    let text = |name: &str| match name {
        "scenes/a.toml" => Some("[[object]]\nname = \"car/flag\"\n".to_string()),
        "scenes/a/cars.toml" => Some("[[object]]\nname = \"car\"\n".to_string()),
        _ => None,
    };
    let all = read(&["scenes/a.toml", "scenes/a/cars.toml"], &text, &known()).unwrap();
    assert_eq!(all.iter().map(|o| o.path.text()).collect::<Vec<_>>(), ["car", "car/flag"]);
    assert_eq!(all[1].at.to_string(), "scenes/a.toml:1");
}

#[test]
fn mistakes_name_the_place_and_the_way_out() {
    for case in table("wrong.toml")["case"].as_array().unwrap() {
        let text = |key: &str| case[key].as_str().unwrap();
        let prefabs = case.get("prefabs").and_then(|p| p.as_table());
        match text_as_scene(text("scene"), prefabs) {
            Ok(_) => panic!("{}: nobody noticed", text("name")),
            Err(fault) => assert_eq!(fault.to_string(), text("says"), "{}", text("name")),
        }
    }
}
