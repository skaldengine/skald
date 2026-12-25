mod support;

use skald_edit::{Named, Plan, Project};
use support::Place;

const HORN: &str = "return component({\n    tone = sound(\"toot\"),\n    shape = model(\"bell\"),\n    loud = 2,\n})\n";
const CAR: &str = "[root]\nmodel = \"car\"\nhorn.loud = 3   # wakes everybody\nhorn.tone = \"toot\"\n";
const STREET: &str = "[[object]]\nname = \"taxi\"\nprefab = \"car\"\nset.\"trailer\".horn.loud = 1\n\n\
                      [[object]]\nname = \"horn\"\nmodel = { name = \"bell\" }\n\"game:horn\" = { shape = \"bell\", tone = \"bell\" }\n";
const SCRIPT: &str = "world:spawn({ name = \"bus\", horn = { loud = 4 } })\nlocal h = bus:get(\"horn\")\n\
                      print(\"horn\", settings:get(\"horn\"))\n";

fn game(name: &str) -> (Place, Project) {
    let g = Place::new(
        name,
        &[
            ("scenes/street.toml", STREET),
            ("scripts/street.luau", SCRIPT),
            ("scripts/components/horn.luau", HORN),
            ("prefabs/car.toml", CAR),
            ("models/car.skraw", "car"),
            ("models/bell.skraw", "bell"),
            ("sounds/toot.wav", "toot"),
            ("sounds/bell.wav", "ding"),
        ],
    );
    let mut p = Project::new(g.game());
    p.open_scene("street").unwrap();
    (g, p)
}
fn to(p: &Project, from: &str, to: &str) -> Plan {
    p.plan_move(&[(from.into(), to.into())])
}

#[test]
fn a_component_changes_its_name_where_objects_have_it() {
    let (g, mut p) = game("component_name");
    let plan = to(&p, "scripts/components/horn.luau", "scripts/components/siren.luau");
    assert!(plan.refusals.is_empty(), "{:?}", plan.refusals);
    let left: Vec<u32> = plan.places.iter().filter(|p| !p.on).map(|p| p.found.line).collect();
    assert_eq!(left, [3, 3]);
    p.carry_out(&plan).unwrap();
    assert_eq!(g.read("prefabs/car.toml"), CAR.replace("horn", "siren"));
    let street = STREET.replace("horn.loud", "siren.loud").replace("game:horn", "game:siren");
    assert_eq!(g.read("scenes/street.toml"), street);
    let script = SCRIPT.replace("horn = {", "siren = {").replace("bus:get(\"horn\")", "bus:get(\"siren\")");
    assert_eq!(g.read("scripts/street.luau"), script);
    p.undo().unwrap();
    assert_eq!((g.read("prefabs/car.toml"), g.read("scenes/street.toml")), (CAR.into(), STREET.into()));
    let away = to(&p, "scripts/components/horn.luau", "scripts/old/horn.luau");
    assert!(away.refusals[0].contains("stays in scripts/components"), "{:?}", away.refusals);
}
#[test]
fn a_component_says_what_its_keys_name() {
    let (g, mut p) = game("component_keys");
    let plan = to(&p, "models/bell.skraw", "models/gong.skraw");
    p.carry_out(&plan).unwrap();
    let street = STREET.replace("name = \"bell\"", "name = \"gong\"").replace("shape = \"bell\"", "shape = \"gong\"");
    assert_eq!(g.read("scenes/street.toml"), street);
    assert_eq!(g.read("scripts/components/horn.luau"), HORN.replace("bell", "gong"));
    let plan = to(&p, "sounds/toot.wav", "sounds/honk.wav");
    p.carry_out(&plan).unwrap();
    assert_eq!(g.read("prefabs/car.toml"), CAR.replace("toot", "honk"));
    let uses = p.uses(Named::Prefab, "car");
    assert_eq!(uses.all.iter().map(|u| (u.file.as_str(), u.sure)).collect::<Vec<_>>(), [("scenes/street.toml", true)]);
}
#[test]
fn a_file_that_was_made_and_moved_comes_back_in_one_go() {
    let (g, mut p) = game("component_again");
    p.act("component.new", &serde_json::json!({ "name": "bell" }).into()).unwrap();
    p.save().unwrap();
    let plan = to(&p, "scripts/components/bell.luau", "scripts/components/gong.luau");
    p.carry_out(&plan).unwrap();
    let made = g.read("scripts/components/gong.luau");
    p.undo().unwrap();
    p.undo().unwrap();
    p.save().unwrap();
    assert!(!g.game().join("scripts/components/bell.luau").exists());
    p.redo().unwrap();
    p.redo().unwrap();
    assert_eq!(g.read("scripts/components/gong.luau"), made);
}
