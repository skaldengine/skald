use crate::{act, example, fails, game, project};
use serde_json::{Value, json};

type Side = Vec<(&'static str, Value)>;

fn add(name: &str) -> Side {
    let word = name.rsplit('/').next().unwrap();
    vec![("object.add", json!({"name": name, "with": {"model": word}}))]
}
fn set(what: &str, key: &str, value: Value) -> Side {
    vec![("object.set", json!({"what": what, "key": key, "value": value}))]
}
fn sides() -> Vec<[Side; 2]> {
    let rename = || vec![("object.rename", json!({"what": "car", "name": "taxi"}))];
    let delete = || vec![("object.delete", json!({"what": "car"}))];
    let garage = vec![("object.move", json!({"what": "van", "to": "garage", "keep": "local"}))];
    vec![
        [add("car/flag"), add("van/flag")],
        [rename(), set("car/lamp", "light.power", json!(90))],
        [rename(), set("car", "pos", json!([4, 0, 30]))],
        [garage, set("van", "pos", json!([8, 0, 30]))],
        [rename(), add("car/flag")],
        [add("tree"), add("bench")],
        [add("car/flag"), add("car/horn")],
        [delete(), set("car/wheel", "wheel.radius", json!(0.4))],
        [delete(), add("car/flag")],
    ]
}
fn by_text(base: &str, case: &toml::Value, side: &str) -> String {
    if let Some(gone) = case.get("delete").filter(|_| side == "one") {
        let own = [format!("name = \"{}\"\n", gone.as_str().unwrap()), format!("name = \"{}/", gone.as_str().unwrap())];
        let blocks = base.split("\n\n").filter(|b| !own.iter().any(|o| b.contains(o)));
        return blocks.collect::<Vec<_>>().join("\n\n");
    }
    case[side]
        .as_array()
        .unwrap()
        .iter()
        .fold(base.to_string(), |text, change| text.replace(change[0].as_str().unwrap(), change[1].as_str().unwrap()))
}

#[test]
fn commands_write_what_the_nine_merges_were_tried_with() {
    let all: toml::Table = example("merge.toml").parse().unwrap();
    let base = all["base"].as_str().unwrap();
    let cases = all["case"].as_array().unwrap();
    assert_eq!(cases.len(), sides().len());
    for (case, sides) in cases.iter().zip(sides()) {
        for (word, side) in ["one", "two"].into_iter().zip(sides) {
            let (place, mut p) = game("merge", &[("scenes/s.toml", base)]);
            p.open_scene("s").unwrap();
            for (name, args) in side {
                act(&mut p, name, args);
            }
            p.save().unwrap();
            let name = case["name"].as_str().unwrap();
            assert_eq!(place.read("scenes/s.toml"), by_text(base, case, word), "{name}: {word}");
        }
    }
}

#[test]
fn a_child_that_lost_its_parent_in_a_merge_is_put_back() {
    let all: toml::Table = example("merge.toml").parse().unwrap();
    let base = all["base"].as_str().unwrap();
    let cases = all["case"].as_array().unwrap();
    let case = cases.iter().find(|c| c.get("says").is_some()).unwrap();
    let both = by_text(&by_text(base, case, "two"), case, "one");
    let (place, _) = game("merged", &[("scenes/s.toml", &both)]);
    let mut p = project(&place);
    p.open_scene("s").unwrap();
    let wrong = fails(&mut p, "object.add", json!({"name": "car/horn"}));
    assert!(wrong.contains("there is no object 'car'"), "{wrong}");
    let still = act(&mut p, "object.set", json!({"what": "van", "key": "tags", "value": ["x"], "dry": true}));
    assert!(still.warnings[0].contains(case["says"].as_str().unwrap()), "{:?}", still.warnings);
    act(&mut p, "object.move", json!({"what": "car/flag", "to": "taxi"}));
    p.save().unwrap();
    assert_eq!(place.read("scenes/s.toml"), both.replace("car/flag", "taxi/flag"));
}
