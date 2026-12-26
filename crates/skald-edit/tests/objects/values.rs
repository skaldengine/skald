use crate::{act, fails, game, street, trip, value};
use serde_json::{Value, json};

fn after(name: &str, scene: &str, all: &[(&str, &str, Value)]) -> String {
    let car = crate::example("game/prefabs/car.toml");
    let (place, mut p) = game(name, &[("scenes/s.toml", scene), ("prefabs/car.toml", &car)]);
    for (what, key, value) in all {
        trip(&place, &mut p, "object.set", json!({"what": what, "key": key, "value": value, "scene": "s"}));
    }
    place.read("scenes/s.toml")
}

#[test]
fn only_what_differs_is_written() {
    let taxi = "[[object]]\nname = \"taxi\"\nprefab = \"car\"\n";
    let one = |what: &str, key: &str, value: Value| after("differs", taxi, &[(what, key, value)]);
    assert_eq!(one("taxi", "driver.speed", json!(30)), format!("{taxi}driver = {{ speed = 30 }}\n"));
    assert_eq!(one("taxi/lamp_l", "light.power", json!(90)), format!("{taxi}set.\"lamp_l\".light.power = 90\n"));
    assert_eq!(one("taxi/lamp_l", "light.dir.1", json!(-1)), format!("{taxi}set.\"lamp_l\".light.dir = [0, -1, -1]\n"));
    assert_eq!(one("taxi/lamp_l", "light", json!(false)), format!("{taxi}set.\"lamp_l\".light = false\n"));
    assert_eq!(one("taxi/lamp_l", "light.power", json!(160)), taxi);
    assert_eq!(one("taxi", "model", json!("cab")), format!("{taxi}model = \"cab\"\n"));
    assert_eq!(one("taxi", "pos", json!("1;2;3.5")), format!("{taxi}pos = [1, 2, 3.5]\n"));
    let there_and_back = [
        ("taxi/lamp_l", "light.power", json!("*0.5")),
        ("taxi/lamp_r", "glow", json!(3)),
        ("taxi/lamp_l", "light.power", json!("*2")),
        ("taxi/lamp_r", "glow", json!(0)),
        ("taxi", "active", json!(false)),
        ("taxi", "active", json!(true)),
    ];
    let text = after("differs", taxi, &there_and_back);
    assert!(!text.contains("light") && !text.contains("active"), "{text}");
}

#[test]
fn short_forms_become_long_only_when_needed() {
    let crate_ = "[[object]]\nname = \"box\"\nmodel = \"crate\" # wood\nbody = 5\ncollider = \"box\"\n";
    let one = |key: &str, value: Value| after("short", crate_, &[("box", key, value)]);
    assert_eq!(one("model.name", json!("barrel")), crate_.replace("crate", "barrel"));
    assert_eq!(one("body.mass", json!(7)), crate_.replace("= 5", "= 7"));
    assert_eq!(one("body.fast", json!(true)), crate_.replace("= 5", "= { mass = 5, fast = true }"));
    assert_eq!(one("body.active", json!(false)), crate_.replace("= 5", "= { mass = 5, active = false }"));
    assert_eq!(one("body", json!(false)), crate_.replace("body = 5\n", ""));
    let lamp = "[[object]]\nname = \"box\"\nlight = { kind = \"spot\" }\n";
    assert_eq!(
        after("short", lamp, &[("box", "light.kind", json!("point"))]),
        lamp.replace("{ kind = \"spot\" }", "true")
    );
}

#[test]
fn get_says_where_a_value_comes_from() {
    let (_place, mut p) = street("get");
    p.open_scene("street").unwrap();
    let lamp = act(&mut p, "object.get", json!({"what": "patrol/lamp_l"})).more["objects"][0].clone();
    assert_eq!(lamp["values"]["light"]["color"], json!([0.8, 0.9, 1]));
    assert_eq!(lamp["from"]["light.color"], json!("prefabs/police.toml:4"));
    assert_eq!(lamp["from"]["light.power"], json!("prefabs/car.toml:37"));
    assert!(lamp["defaults"].as_array().unwrap().contains(&json!("light.unit")));
    assert_eq!((&lamp["line"], &lamp["written"]), (&json!(34), &json!({})));
    assert_eq!(lamp["local"]["pos"], json!([-0.62, 0.66, -2.05]));
    assert_eq!(lamp["world"]["pos"], json!([-2.05, 0.66, 5.62]));
    assert_eq!(value(&mut p, "taxi/lamp_l", "light.power"), json!(90));
    let far = act(&mut p, "object.get", json!({"what": "taxi/*", "key": "pos", "world": true})).more["objects"].clone();
    assert_eq!(far.as_array().unwrap().len(), 8);
    let wheel = far.as_array().unwrap().iter().find(|o| o["path"] == "taxi/wheel_fl").unwrap();
    assert_eq!(wheel["value"], json!([3.2, 0.35, -13.3]));
    assert_eq!(far[0]["value"], json!([4.0, 1.4, -12.0]));
}

#[test]
fn changes_are_named_one_by_one() {
    let (_place, mut p) = street("told");
    p.open_scene("street").unwrap();
    let args = json!({"what": "taxi/lamp_l", "with": {"light.power": 50, "glow": 2}});
    let answer = act(&mut p, "object.set", args);
    let told: Vec<Value> = answer.changed.iter().map(|c| json!([c.object, c.key, c.old, c.new, c.line])).collect();
    assert_eq!(told, [json!(["taxi/lamp_l", "light.power", 90, 50, 10]), json!(["taxi/lamp_l", "glow", null, 2, 11])]);
    assert_eq!(answer.undo.as_deref(), Some("Set glow, light.power of taxi/lamp_l"));
    let answer = act(&mut p, "object.add", json!({"name": "bus", "with": {"model": "bus"}}));
    let new = &answer.changed[0];
    assert_eq!((new.object.as_str(), new.key.as_str(), &new.new), ("bus", "", &json!({"name": "bus", "model": "bus"})));
    let answer = act(&mut p, "object.move", json!({"what": "bus", "before": "taxi"}));
    let told: Vec<(&str, &str)> = answer.changed.iter().map(|c| (c.object.as_str(), c.key.as_str())).collect();
    assert_eq!(told, [("bus", "order")]);
}

#[test]
fn a_row_varies_and_the_same_seed_repeats_it() {
    let row = "[[object]]\nname = \"tree\"\nmodel = \"fir\"\nrot = [90, 0, 0]\n\n[[object]]\nname = \"bush\"\n\
               model = \"bush\"\nscale = [1, 2, 1]\n\n[[object]]\nname = \"leaf\"\nrot = 10\nmodel = \"leaf\"\n";
    let vary = |with: Value| {
        let (place, mut p) = game("vary", &[("scenes/s.toml", row)]);
        let mut args = json!({"what": ["tree", "bush", "leaf"], "scene": "s"});
        args.as_object_mut().unwrap().extend(with.as_object().unwrap().clone());
        trip(&place, &mut p, "object.vary", args);
        let all = [("tree", "rot"), ("bush", "rot"), ("leaf", "rot"), ("tree", "scale"), ("bush", "scale")];
        all.map(|(what, key)| value(&mut p, what, key))
    };
    let one = vary(json!({"turn": 20, "scale": 0.2}));
    assert_eq!(one, vary(json!({"turn": 20, "scale": 0.2})));
    assert_ne!(one, vary(json!({"turn": 20, "scale": 0.2, "seed": 1})));
    let yaw = one[0][0].as_f64().unwrap();
    assert!((70.0..=110.0).contains(&yaw) && yaw != 90.0 && one[0][1] == json!(0), "{one:?}");
    assert!((-10.0..=30.0).contains(&one[2].as_f64().unwrap()), "{one:?}");
    assert!((0.8..=1.2).contains(&one[3].as_f64().unwrap()), "{one:?}");
    let [x, y] = [0, 1].map(|i| one[4][i].as_f64().unwrap());
    assert!((y - 2.0 * x).abs() < 0.01, "{one:?}");
    let still = vary(json!({"turn": 20}));
    assert_eq!((&still[0], &still[4]), (&one[0], &json!([1, 2, 1])));
    let (_place, mut p) = game("vary_no", &[("scenes/s.toml", row)]);
    assert!(fails(&mut p, "object.vary", json!({"what": "tree", "scene": "s"})).contains("say what may differ"));
    let large = json!({"what": "tree", "scale": 1, "scene": "s"});
    assert!(fails(&mut p, "object.vary", large).contains("below 1"));
}

#[test]
fn a_single_value_of_a_short_form_can_be_set_directly() {
    let scene =
        "[[object]]\nname = \"torch\"\nlight = true\nbody = 5\n\n[[object]]\nname = \"taxi\"\nprefab = \"car\"\n";
    let car = crate::example("game/prefabs/car.toml");
    let (place, mut p) = game("direct", &[("scenes/s.toml", scene), ("prefabs/car.toml", &car)]);
    p.open_scene("s").unwrap();
    let all = p.objects("scenes/s.toml").unwrap();
    let [torch, taxi] = ["torch", "taxi"].map(|name| p.object_item(&all, all.at(name).unwrap()).unwrap());
    p.set(torch, "light.range", json!(7)).unwrap();
    p.set(torch, "body.fast", json!(true)).unwrap();
    p.set(taxi, "driver.speed", json!(30)).unwrap();
    p.save().unwrap();
    let text = place.read("scenes/s.toml");
    assert!(text.contains("light = { range = 7 }\nbody = { mass = 5, fast = true }\n"), "{text}");
    assert!(text.ends_with("prefab = \"car\"\ndriver = { speed = 30 }\n"), "{text}");
}
