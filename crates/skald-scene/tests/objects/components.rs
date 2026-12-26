use crate::{driver, known};
use serde::Serialize;
use serde_json::{Value, json};
use skald_scene::{
    BoatDesc, CamDesc, ColliderDesc, EffectAt, EmitterDesc, EntityDesc, FireDesc, LadderDesc, LightDesc, PlaneDesc,
    RopeDesc, VehicleDesc, WheelDesc,
    flat2d::{BodyDesc, SpriteDesc},
    object::{Component, Components, Field, Owner, Stated, Values, look, own},
};
use std::collections::BTreeSet;

fn agrees<T: Default + Serialize>(c: &Component, elsewhere: &[&str]) {
    fits(&T::default(), c, elsewhere);
}
fn fits(value: &impl Serialize, c: &Component, elsewhere: &[&str]) {
    let plain = serde_json::to_value(value).unwrap();
    let keys = plain.as_object().unwrap().keys().map(String::as_str);
    let want: BTreeSet<&str> = keys.filter(|k| !elsewhere.contains(k)).collect();
    let have: BTreeSet<&str> = c.fields.iter().map(|f| f.name.as_str()).collect();
    assert_eq!(have, want, "{}", c.name);
}
fn package(name: &str, component: &str) -> Component {
    let file = format!("{name}/components/{component}.luau");
    Component { name: component.into(), from: Owner::Package(name.into()), file, ..Default::default() }
}

#[test]
fn the_list_has_every_key_the_engine_reads() {
    let all = Components::engine();
    let of = |name: &str| all.find(name).unwrap();
    agrees::<LightDesc>(of("light"), &[]);
    agrees::<VehicleDesc>(of("vehicle"), &["name", "body", "wheel"]);
    agrees::<WheelDesc>(of("wheel"), &["model", "at", "turn"]);
    agrees::<CamDesc>(of("camera"), &["pos", "target"]);
    let moving = ["fast", "gravity", "drag", "spin_drag", "lock", "center"];
    agrees::<ColliderDesc>(of("collider"), &moving);
    assert!(moving.iter().all(|k| of("body").field(k).is_some()));
    agrees::<SpriteDesc>(of("sprite"), &[]);
    agrees::<BodyDesc>(of("body2d"), &[]);
    agrees::<EffectAt>(of("effect"), &[]);
    agrees::<BoatDesc>(of("boat"), &[]);
    agrees::<PlaneDesc>(of("plane"), &[]);
    agrees::<LadderDesc>(of("ladder"), &[]);
    agrees::<RopeDesc>(of("rope"), &[]);
    agrees::<EmitterDesc>(of("sound"), &["name", "on", "path", "box", "yaw"]);
    let fire = FireDesc { bright: Some(1.0), color: Some([1.0; 3]), ..Default::default() };
    fits(&fire, of("fire"), &[]);
}

#[test]
fn every_component_of_the_engine_is_in_the_list() {
    let all = Components::engine();
    let names: Vec<&str> = all.iter().map(|c| c.name.as_str()).collect();
    let want = "model body collider vehicle wheel light camera character car climb breaks falls sprite fire effect boat \
                plane ladder rope body2d sound";
    assert_eq!(names, want.split_whitespace().collect::<Vec<_>>());
}

#[test]
fn the_looks_are_keys_of_an_entity() {
    let plain = serde_json::to_value(EntityDesc::default()).unwrap();
    for field in &look().fields {
        assert!(plain.get(&field.name).is_some() && own().field(&field.name).is_none(), "{}", field.name);
    }
}

#[test]
fn defaults_fit_and_every_key_is_explained() {
    for c in known().iter().filter(|c| c.from == Owner::Engine).chain([own(), look()]) {
        assert!(!c.help.is_empty() && c.main.as_ref().is_none_or(|m| c.field(m).is_some()), "{}", c.name);
        for f in &c.fields {
            assert!(!f.help.is_empty(), "{}.{}", c.name, f.name);
            let read = f.default.clone().map(|v| f.read(&f.name, v));
            assert!(read.is_none_or(|r| r.is_ok()), "{}.{}: {:?}", c.name, f.name, f.default);
        }
    }
}

#[test]
fn the_list_survives_json() {
    for c in known().iter() {
        let text = serde_json::to_string(c).unwrap();
        assert_eq!(serde_json::from_str::<Component>(&text).unwrap(), *c, "{text}");
    }
    let light = serde_json::to_value(known().find("light").unwrap()).unwrap();
    assert_eq!((&light["from"], &light["fields"][1]["want"]), (&json!("engine"), &json!("number")));
    let radius = light["fields"].as_array().unwrap().iter().find(|f| f["name"] == "radius").unwrap();
    assert_eq!(radius["default"].to_string(), "0.15");
}

#[test]
fn stated_values_lie_over_the_defaults() {
    let at = skald_scene::object::At::new("scenes/x.toml", 3);
    let stated = Values::from([("speed".into(), Stated { value: json!(30), at })]);
    let want = json!({ "active": true, "speed": 30, "lamps": ["lamp_l", "lamp_r"] });
    assert_eq!(Value::Object(driver().full(&stated)), want);
}

#[test]
fn a_name_belongs_to_one_component() {
    let mut all = known();
    let mut says = |c: Component| all.add(c).unwrap_err();
    let again =
        "the component 'driver' exists twice: scripts/components/driver.luau and scripts/components/driver.luau";
    assert_eq!(says(driver()), again);
    let light = says(package("cars", "light"));
    assert_eq!(light, "the engine already has a component 'light'. Rename cars/components/light.luau");
    let tags = says(package("cars", "tags"));
    assert_eq!(tags, "'tags' cannot be a component: every object already has a key with this name");
    assert!(says(package("cars", "Big Door")).contains("may only have a-z, 0-9 and _"));
    let start = Field { name: "start".into(), ..Default::default() };
    let start = says(Component { fields: vec![start], ..package("cars", "engine_sound") });
    assert!(start.starts_with("engine_sound.start: a component cannot have a key 'start'"), "{start}");
}

#[test]
fn two_packages_may_bring_the_same_name() {
    let mut all = known();
    all.add(package("cars", "door")).unwrap();
    assert_eq!(all.word(all.find("door").unwrap()), "door");
    all.add(package("houses", "door")).unwrap();
    let says = all.find("door").unwrap_err();
    assert_eq!(says, "the component 'door' comes from cars and houses. Say which one: \"cars:door\"");
    let one = all.find("houses:door").unwrap();
    assert_eq!((one.from.to_string().as_str(), all.word(one).as_str()), ("houses", "houses:door"));
    assert_eq!(all.word(all.find("engine:light").unwrap()), "light");
    assert_eq!(all.find("roofs:door").unwrap_err(), "there is no component 'door' in 'roofs'");
}
