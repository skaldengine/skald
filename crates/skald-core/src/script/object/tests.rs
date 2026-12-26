use super::{declared, gather};
use crate::scene::object::{Component, Field, Owner, Range, Want};
use serde_json::json;
use skald_packages::Packages;
use std::path::Path;

const GATE: &str = r#"
local ease = require("skald/ease")
local SLOW = ease.slow

-- Opens when somebody
-- comes near
local Gate = component({
    speed = slider(1.5, 0, 6, "m/s"), -- how fast -- it opens
    label = "a--b",                   -- text on the sign
    open = false,
    way = v3(0, 2.1, 0),
    sides = { "left", "right" },
    more = {},
    glow_color = { 1, 0.5, 0 },
    who = objects(),
    kind = one_of("iron", "wood"),
    colour = need("color"),           -- has to be given
    horn = sound("horn"),
    after = function() end,
    needs = may("object"),
})
Gate.main = "open"

function Gate:tick(dt)
    self.object.pos += self.way * dt * SLOW
end
return Gate
"#;

fn gate(text: &str) -> Result<Component, String> {
    declared("gate", Owner::Game, "scripts/components/gate.luau", text)
}

#[test]
fn a_declaration_becomes_a_list_of_fields() {
    let c = gate(GATE).unwrap();
    let names: Vec<&str> = c.fields.iter().map(|f| f.name.as_str()).collect();
    let order = "speed label open way sides more glow_color who kind colour horn after needs";
    assert_eq!(names.join(" "), order);
    assert_eq!((c.help.as_str(), c.main.as_deref()), ("Opens when somebody comes near", Some("open")));
    let field = |name: &str| c.field(name).unwrap().clone();
    let range = Some(Range { least: 0.0, most: 6.0, unit: "m/s".into() });
    let speed = Field { range, help: "how fast -- it opens".into(), ..plain("speed", Want::Number, json!(1.5)) };
    assert_eq!(field("speed"), speed);
    let label = Field { help: "text on the sign".into(), ..plain("label", Want::Text, json!("a--b")) };
    assert_eq!(field("label"), label);
    assert_eq!(field("open"), plain("open", Want::YesNo, json!(false)));
    assert_eq!(field("way"), plain("way", Want::Vector, json!([0, 2.1, 0])));
    assert_eq!(field("sides"), plain("sides", Want::List, json!(["left", "right"])));
    assert_eq!(field("glow_color"), plain("glow_color", Want::Color, json!([1, 0.5, 0])));
    assert_eq!(field("more"), plain("more", Want::Table, json!({})));
    assert_eq!(field("who"), plain("who", Want::Objects, json!([])));
    let kinds = Want::Choice(vec!["iron".into(), "wood".into()]);
    assert_eq!(field("kind"), plain("kind", kinds, json!("iron")));
    assert_eq!(field("horn"), plain("horn", Want::Asset("sound".into()), json!("horn")));
    assert_eq!((field("colour").must, field("colour").default), (true, None));
    assert_eq!((field("after").want, field("needs").want), (Want::Function, Want::Object));
}
fn plain(name: &str, want: Want, default: serde_json::Value) -> Field {
    Field { name: name.into(), want, default: Some(default), ..Default::default() }
}

#[test]
fn a_wrong_file_says_what_is_wrong() {
    let cases = [
        ("return 3", "scripts/components/gate.luau: the file has to end with return and what component({ … }) gave"),
        ("local x = = 3", "scripts/components/gate.luau:1: "),
        ("return component({ a = need(\"nmber\") })", "scripts/components/gate.luau:1: there is no kind 'nmber'"),
        ("return component({ a = world.time })", "the value of 'a' is only known while the game runs"),
        ("return component({ 5 })", "component({ … }) needs a name for every value"),
        (
            "local G = component({ speed = 1 })\nG.help = { sped = \"fast\" }\nreturn G",
            "help or main names 'sped', but gate has no such key, did you mean 'speed'?",
        ),
        ("while true do end", "the script runs for more than 3 s"),
    ];
    for (text, expected) in cases {
        let e = gate(text).unwrap_err();
        assert!(e.contains(expected) && e.starts_with("scripts/components/gate.luau"), "{text}\n{e}");
    }
}

#[test]
fn a_game_adds_its_components_like_the_engine() {
    let game = Path::new(env!("CARGO_MANIFEST_DIR")).join("../skald-scene/tests/objects/game");
    let found = gather(&Packages { game, ..Default::default() });
    assert_eq!(found.failed, Vec::<String>::new());
    let driver = found.all.find("driver").unwrap();
    assert_eq!((&driver.from, driver.help.as_str()), (&Owner::Game, "Drives a car with the keys"));
    assert_eq!(driver.field("speed").unwrap().help, "Top speed in m/s");
    assert_eq!(driver.field("lamps").unwrap().default, Some(json!(["lamp_l", "lamp_r"])));
    assert!(found.all.find("light").is_ok());
}
